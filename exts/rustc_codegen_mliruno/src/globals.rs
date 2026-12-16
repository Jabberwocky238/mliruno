//! 一个 CGU 里的全局量：静态量、常量引用的匿名内存（字符串字面量等）、虚表，以及取函数地址时的函数声明。
//!
//! 全局量一律是 `llvm.mlir.global`，类型按字节：没有指针的是 `!llvm.array<N x i8>` 加 `value = dense<..>`；
//! 带指针（重定位）的是 packed 结构体，按"字节段 / 指针"交替切开，在初始化区域里用 `insertvalue` 拼起来，
//! 指针取 `llvm.mlir.addressof` 再按偏移 `getelementptr`。

use std::collections::{BTreeMap, HashMap, HashSet};

use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::mir::interpret::{AllocId, ConstAllocation, GlobalAlloc, read_target_uint};
use rustc_middle::ty::{self, Instance, TypingEnv};
use rustc_span::def_id::DefId;

use mliruno::context::{Attribute, Op as _, Str, Type, ValueId};
use mliruno::format::Exec;
use mliruno::format::dialects::llvm::{AddressOfOp, ConstantOp, GEPOp, GlobalOp, InsertValueOp, IntToPtrOp, ReturnOp, UndefOp};

use rustc_data_structures::marker::IntoDynSyncSend;

use crate::build::{self, Built};

use crate::cx::Cx;

/// 指针指向哪里
pub(crate) enum Target {
    /// 全局量或函数的符号
    Symbol(String),
    /// 不占内存的分配：任意非空、对齐的地址
    Dangling(u64),
}

pub(crate) struct Unit<'tcx> {
    cx: Cx<'tcx>,
    /// 外部函数声明：符号 → 文本
    pub(crate) decls: BTreeMap<String, String>,
    /// 外部静态量声明：符号 → 文本
    static_decls: BTreeMap<String, String>,
    /// 全局量定义（直接建成 op，组装时打印，见 [`Built`]）
    built: IntoDynSyncSend<Option<Built<'tcx>>>,
    /// 匿名内存（含虚表）→ 符号
    names: HashMap<AllocId, String>,
    /// 本 CGU 定义的符号（函数与静态量），组装时剔除同名声明
    pub(crate) defined: HashSet<String>,
    /// 已命名、还没生成的匿名内存（按命名的先后）
    pending: Vec<(String, AllocId, ConstAllocation<'tcx>)>,
    /// 正在生成的静态量要放进的节（`#[link_section]`；[`Unit::define_static`] 里临时设上）
    section: Option<String>,
    /// 匿名内存的名字前缀；`None` 是单个函数的局部 Unit：名字是占位名，合并时换成 CGU 里的名字（见 [`Unit::absorb`]）
    prefix: Option<String>,
}

/// 局部 Unit 里匿名内存的占位名 `__mliruno_ph<k>x`（`k` 是命名的先后；末尾的 `x` 使 `ph1x` 不是 `ph12x` 的一段）
const PLACEHOLDER: &str = "__mliruno_ph";

impl<'tcx> Unit<'tcx> {
    pub(crate) fn new(cx: Cx<'tcx>, cgu: &str) -> Self {
        let prefix = Some(cgu.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect());
        Unit {
            cx,
            decls: BTreeMap::new(),
            static_decls: BTreeMap::new(),
            built: IntoDynSyncSend(None),
            names: HashMap::new(),
            defined: HashSet::new(),
            pending: Vec::new(),
            section: None,
            prefix,
        }
    }

    /// 翻译单个函数用的局部 Unit：可与同一 CGU 的其他函数并行翻译，之后按原顺序 [`absorb`](Unit::absorb) 进 CGU 的 Unit
    pub(crate) fn local(cx: Cx<'tcx>) -> Self {
        Unit {
            cx,
            decls: BTreeMap::new(),
            static_decls: BTreeMap::new(),
            built: IntoDynSyncSend(None),
            names: HashMap::new(),
            defined: HashSet::new(),
            pending: Vec::new(),
            section: None,
            prefix: None,
        }
    }

    /// 并入一个函数的局部 Unit，返回换好名字的函数文本。按函数在 CGU 里的顺序调用：
    /// 匿名内存按函数里首次引用的先后在这里重新命名，与整个 CGU 串行翻译时的名字、顺序都相同
    pub(crate) fn absorb(&mut self, local: Unit<'tcx>, text: &str) -> String {
        debug_assert!(local.prefix.is_none());
        let names: Vec<String> = local.pending.into_iter().map(|(_, id, alloc)| self.anon(id, alloc)).collect();
        for (sym, d) in local.decls {
            self.decls.entry(sym).or_insert(d);
        }
        for (sym, d) in local.static_decls {
            self.static_decls.entry(sym).or_insert(d);
        }
        self.defined.extend(local.defined);
        if names.is_empty() {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(i) = rest.find(PLACEHOLDER) {
            out.push_str(&rest[..i]);
            let tail = &rest[i + PLACEHOLDER.len()..];
            let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
            match (tail[..digits].parse::<usize>(), tail.as_bytes().get(digits)) {
                (Ok(k), Some(b'x')) if k < names.len() => {
                    out.push_str(&names[k]);
                    rest = &tail[digits + 1..];
                }
                _ => {
                    out.push_str(PLACEHOLDER);
                    rest = tail;
                }
            }
        }
        out.push_str(rest);
        out
    }

    /// 指针的去向；需要的全局量 / 声明顺手记下
    pub(crate) fn target(&mut self, id: AllocId) -> Result<Target, String> {
        let tcx = self.cx.tcx;
        Ok(match tcx.global_alloc(id) {
            GlobalAlloc::Memory(alloc) => {
                if alloc.inner().len() == 0 {
                    Target::Dangling(alloc.inner().align.bytes())
                } else {
                    Target::Symbol(self.anon(id, alloc))
                }
            }
            GlobalAlloc::VTable(ty, dyn_ty) => {
                let principal = dyn_ty.principal().map(|p| tcx.instantiate_bound_regions_with_erased(p));
                let vid = tcx.vtable_allocation((ty, principal));
                Target::Symbol(self.anon(vid, tcx.global_alloc(vid).unwrap_memory()))
            }
            GlobalAlloc::Function { instance } => Target::Symbol(self.declare_fn(instance)?),
            GlobalAlloc::Static(def_id) => Target::Symbol(self.static_symbol(def_id)?),
            GlobalAlloc::TypeId { .. } => Target::Dangling(0),
        })
    }

    /// 函数地址：符号（顺手记声明）
    pub(crate) fn fn_addr(&mut self, instance: Instance<'tcx>) -> Result<String, String> {
        self.declare_fn(instance)
    }

    /// `ty` 实现 `principal` 的虚表
    pub(crate) fn vtable(&mut self, ty: ty::Ty<'tcx>, principal: Option<ty::ExistentialTraitRef<'tcx>>) -> String {
        let tcx = self.cx.tcx;
        let vid = tcx.vtable_allocation((ty, principal));
        self.anon(vid, tcx.global_alloc(vid).unwrap_memory())
    }

    fn anon(&mut self, id: AllocId, alloc: ConstAllocation<'tcx>) -> String {
        if let Some(n) = self.names.get(&id) {
            return n.clone();
        }
        let name = match &self.prefix {
            Some(p) => format!("__mliruno_{p}_{}", self.names.len()),
            None => format!("{PLACEHOLDER}{}x", self.names.len()),
        };
        self.names.insert(id, name.clone());
        self.pending.push((name.clone(), id, alloc));
        name
    }

    /// 静态量的符号；不在本 CGU 定义的先记一条外部声明
    fn static_symbol(&mut self, def_id: DefId) -> Result<String, String> {
        let tcx = self.cx.tcx;
        let tls = if tcx.codegen_fn_attrs(def_id).flags.contains(CodegenFnAttrFlags::THREAD_LOCAL) { ", thread_local_" } else { "" };
        let sym = tcx.symbol_name(Instance::mono(tcx, def_id)).name.to_string();
        if !self.static_decls.contains_key(&sym) {
            let ty = tcx.type_of(def_id).instantiate_identity().skip_norm_wip();
            let size = self.cx.size_of(ty).max(1);
            self.static_decls.insert(
                sym.clone(),
                format!(
                    "\"llvm.mlir.global\"() <{{global_type = !llvm.array<{size} x i8>, linkage = #llvm.linkage<external>, sym_name = {}{tls}}}> ({{\n}}) : () -> ()\n",
                    quote(&sym)
                ),
            );
        }
        Ok(sym)
    }

    /// 线程局部静态量的符号（`ThreadLocalRef`）
    pub(crate) fn thread_local_symbol(&mut self, def_id: DefId) -> Result<String, String> {
        self.static_symbol(def_id)
    }

    /// 取地址用到的函数：按它的 ABI 记一条声明（本 CGU 定义了的在组装时剔除）
    fn declare_fn(&mut self, instance: Instance<'tcx>) -> Result<String, String> {
        let tcx = self.cx.tcx;
        let sym = tcx.symbol_name(instance).name.to_string();
        if self.decls.contains_key(&sym) {
            return Ok(sym);
        }
        let abi = tcx
            .fn_abi_of_instance(TypingEnv::fully_monomorphized().as_query_input((instance, ty::List::empty())))
            .map_err(|e| format!("`{instance}` 的 ABI：{e:?}"))?;
        let (params, ret) = self
            .cx
            .lower_sig(abi.args.iter().map(|a| a.layout), abi.ret.layout)
            .ok_or_else(|| format!("`{instance}` 的签名"))?;
        // R39 过渡：声明还是文本（与调用一起改成建 op）
        let params: Vec<String> = params.iter().map(ToString::to_string).collect();
        self.decls.insert(sym.clone(), func_decl(&sym, &params, ret.map(|t| t.to_string()).as_deref()));
        Ok(sym)
    }

    /// 定义本 CGU 的静态量
    pub(crate) fn define_static(&mut self, def_id: DefId, internal: bool) -> Result<(), String> {
        let tcx = self.cx.tcx;
        let tls = tcx.codegen_fn_attrs(def_id).flags.contains(CodegenFnAttrFlags::THREAD_LOCAL);
        let sym = tcx.symbol_name(Instance::mono(tcx, def_id)).name.to_string();
        let alloc = tcx.eval_static_initializer(def_id).map_err(|_| "静态量的初值求值失败".to_string())?;
        let constant = alloc.inner().mutability.is_not();
        // `#[link_section = ".."]` 放进那一节；`#[used]`（含 linker 形式）不许按没人用删掉——同 cg_llvm 的 llvm.used /
        // llvm.compiler.used：salsa / inventory 经 `.init_array` 里的静态登记构造函数，丢了就"ingredient was not registered"
        let attrs = tcx.codegen_fn_attrs(def_id);
        let used = attrs.flags.intersects(CodegenFnAttrFlags::USED_COMPILER | CodegenFnAttrFlags::USED_LINKER);
        let section = attrs.link_section.map(|s| s.to_string());
        self.section = section;
        let r = self.global(&sym, alloc, constant && !tls, internal && !used, tls);
        self.section = None;
        r?;
        self.defined.insert(sym);
        Ok(())
    }

    /// 生成一个全局量
    fn global(&mut self, sym: &str, alloc: ConstAllocation<'tcx>, constant: bool, internal: bool, tls: bool) -> Result<(), String> {
        let a = alloc.inner();
        let len = a.len();
        let bytes = a.inspect_with_uninit_and_ptr_outside_interpreter(0..len).to_vec();
        let ptr_size = self.cx.tcx.data_layout.pointer_size().bytes() as usize;
        let ptrs: Vec<(usize, AllocId)> = a.provenance().ptrs().iter().map(|&(o, p)| (o.bytes() as usize, p.alloc_id())).collect();
        // 字符串属性存原文（打印时才转义）；符号名存转义后的（同读入时）
        let section = self.section.as_ref().map(|s| Attribute::Str { lit: Str::from(s.clone()), ty: None });
        let global = |global_type: Type<'static>, value: Option<Attribute<'static>>| GlobalOp {
            global_type,
            constant,
            sym_name: escape(sym),
            linkage: build::dialect_attr("llvm.linkage", if internal { "internal" } else { "external" }),
            thread_local_: tls,
            value,
            alignment: Some(build::int_attr(i128::from(a.align.bytes()), 64)),
            section: section.clone(),
            ..Default::default()
        };
        if ptrs.is_empty() {
            let op = if len == 0 { global(build::bytes(1), Some(build::dense_bytes(&[0]))) } else { global(build::bytes(len), Some(build::dense_bytes(&bytes))) };
            self.built.get_or_insert_with(Built::new).top(GlobalOp::DIALECT, GlobalOp::NAME, op.state());
            return Ok(());
        }
        // 带指针：切成字节段与指针交替的 packed 结构体
        enum Piece {
            Bytes(usize, usize),
            Ptr(AllocId, u64),
        }
        let endian = self.cx.tcx.data_layout.endian;
        let mut pieces = Vec::new();
        let mut at = 0;
        for &(off, id) in &ptrs {
            if off > at {
                pieces.push(Piece::Bytes(at, off));
            }
            let addend = read_target_uint(endian, &bytes[off..off + ptr_size]).unwrap_or(0) as u64;
            pieces.push(Piece::Ptr(id, addend));
            at = off + ptr_size;
        }
        if at < len {
            pieces.push(Piece::Bytes(at, len));
        }
        let elems: Vec<Type<'static>> = pieces
            .iter()
            .map(|p| match p {
                Piece::Bytes(s, e) => build::bytes(e - s),
                Piece::Ptr(..) => build::ptr(),
            })
            .collect();
        let ty = build::packed(&elems);
        // 指针的去向先求好（会记下要生成的匿名内存、声明），再建初值区域
        let mut targets = Vec::new();
        for p in &pieces {
            if let Piece::Ptr(id, addend) = *p {
                targets.push((self.target(id)?, addend));
            }
        }
        let built = self.built.get_or_insert_with(Built::new);
        let g = built.top(GlobalOp::DIALECT, GlobalOp::NAME, global(ty.clone(), None).state());
        let b = built.add_block(g, 0);
        let res = |v: Option<ValueId>| v.expect("op 有结果");
        let mut acc = res(built.push(b, UndefOp::DIALECT, UndefOp::NAME, UndefOp { res: ty.clone(), ..Default::default() }.state()));
        let mut targets = targets.into_iter();
        for (i, p) in pieces.iter().enumerate() {
            let v = match *p {
                Piece::Bytes(s, e) => {
                    let c = ConstantOp { value: build::dense_bytes(&bytes[s..e]), res: elems[i].clone(), ..Default::default() };
                    res(built.push(b, ConstantOp::DIALECT, ConstantOp::NAME, c.state()))
                }
                Piece::Ptr(..) => match targets.next().expect("每个指针一个去向") {
                    (Target::Symbol(name), addend) => {
                        let global_name = Attribute::SymbolRef(vec![Str::from(symbol_ref(&name)[1..].to_string())]);
                        let base = res(built.push(b, AddressOfOp::DIALECT, AddressOfOp::NAME, AddressOfOp { global_name, res: build::ptr(), ..Default::default() }.state()));
                        if addend == 0 {
                            base
                        } else {
                            let gep = GEPOp {
                                base,
                                raw_constant_indices: build::dense_array(32, &[i128::from(addend)]),
                                elem_type: Attribute::Type(Type::int(8)),
                                res: build::ptr(),
                                ..Default::default()
                            };
                            res(built.push(b, GEPOp::DIALECT, GEPOp::NAME, gep.state()))
                        }
                    }
                    (Target::Dangling(align), addend) => {
                        let c = ConstantOp { value: build::int_attr(i128::from(align.max(1) + addend), 64), res: Type::int(64), ..Default::default() };
                        let c = res(built.push(b, ConstantOp::DIALECT, ConstantOp::NAME, c.state()));
                        res(built.push(b, IntToPtrOp::DIALECT, IntToPtrOp::NAME, IntToPtrOp { arg: c, res: build::ptr(), ..Default::default() }.state()))
                    }
                },
            };
            let ins = InsertValueOp { container: acc, value: v, position: build::dense_array(64, &[i as i128]), res: ty.clone(), ..Default::default() };
            acc = res(built.push(b, InsertValueOp::DIALECT, InsertValueOp::NAME, ins.state()));
        }
        built.push(b, ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: vec![acc], ..Default::default() }.state());
        Ok(())
    }

    /// 生成所有待生成的匿名内存（生成过程中可能又引出新的），返回全部全局量与声明的文本
    pub(crate) fn finish(mut self, exec: &dyn Exec) -> Result<(String, Vec<String>), String> {
        while let Some((name, _, alloc)) = self.pending.pop() {
            let constant = alloc.inner().mutability.is_not();
            self.global(&name, alloc, constant, true, false)?;
        }
        let mut decls = Vec::new();
        for (sym, d) in self.decls.iter().chain(self.static_decls.iter()) {
            if !self.defined.contains(sym) {
                decls.push(d.clone());
            }
        }
        Ok((self.built.0.map(|b| b.print(exec)).unwrap_or_default(), decls))
    }
}


/// 字符串属性
pub(crate) fn quote(s: &str) -> String {
    format!("\"{}\"", escape(s))
}

/// 字符串里的 `\` 与 `"` 转义（[`quote`] 去掉两边的引号；建 op 时字符串属性、符号名按这个存）
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// 符号引用：合法的裸标识符直接用，否则加引号
pub(crate) fn symbol_ref(sym: &str) -> String {
    let bare = sym.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && sym.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'));
    if bare { format!("@{sym}") } else { format!("@{}", quote(sym)) }
}

/// `llvm.func` 只有通用形式：`"llvm.func"() <{属性}> (区域) : () -> ()`，这里给出区域之前的部分
/// `sret`：第一个参数是放结果的地址，带 `llvm.sret`（结果的字节数；AArch64 等按它放进专门的寄存器）
pub(crate) fn func_head(sym: &str, params: &[String], ret: Option<&str>, internal: bool, sret: Option<u64>) -> String {
    func_head_with(sym, params, ret, internal, sret, "")
}

/// 同 [`func_head`]，另带若干性质（如 `no_inline, `，各以 `, ` 结尾）
pub(crate) fn func_head_with(sym: &str, params: &[String], ret: Option<&str>, internal: bool, sret: Option<u64>, extra: &str) -> String {
    let linkage = if internal { ", linkage = #llvm.linkage<internal>" } else { "" };
    let attrs = sret.map(|n| format!("{}, ", sret_attrs(params.len(), n))).unwrap_or_default();
    format!(
        "\"llvm.func\"() <{{{attrs}{extra}function_type = !llvm.func<{} ({})>{linkage}, sym_name = {}}}>",
        ret.unwrap_or("void"),
        params.join(", "),
        quote(sym)
    )
}

/// 函数声明（空区域）
pub(crate) fn func_decl(sym: &str, params: &[String], ret: Option<&str>) -> String {
    format!("{} ({{\n}}) : () -> ()\n", func_head(sym, params, ret, false, None))
}

/// `n` 个参数的 `arg_attrs`，第一个带 `llvm.sret`（结果 `size` 字节）
pub(crate) fn sret_attrs(n: usize, size: u64) -> String {
    let mut ds = vec![format!("{{llvm.sret = !llvm.array<{size} x i8>}}")];
    ds.extend(std::iter::repeat_n("{}".to_string(), n.saturating_sub(1)));
    format!("arg_attrs = [{}]", ds.join(", "))
}
