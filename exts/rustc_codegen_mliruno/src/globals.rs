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

use mliruno::context::{At, Attr, AttrData, Op as _, OpId, StaticSingleAssignment, Ty as IrTy, ValueId};
use mliruno::format::Linkage;
use mliruno::format::dialects::llvm::{AddressOfOp, ConstantOp, GEPOp, GlobalOp, InsertValueOp, IntToPtrOp, LLVMFuncOp, ReturnOp, UndefOp};

use rustc_data_structures::marker::IntoDynSyncSend;

use crate::build::Built;

use crate::cx::Cx;

/// 指针指向哪里
pub(crate) enum Target {
    /// 全局量或函数的符号
    Symbol(String),
    /// 不占内存的分配：任意非空、对齐的地址
    Dangling(u64),
}

/// 外部函数的声明：形参与返回类型（`void` 为 `None`）
pub(crate) struct FnDecl {
    pub(crate) params: Vec<IrTy>,
    pub(crate) ret: Option<IrTy>,
}

/// `'tcx`：rustc 的数据（`Cx`、常量内存）；`'s`：生成的 IR用的上下文，与 `'tcx` 无关（IR 不借 `TyCtxt`）
pub(crate) struct Unit<'tcx, 's> {
    cx: Cx<'tcx, 's>,
    /// 外部函数声明：符号 → 形参与返回类型
    /// （`IntoDynSyncSend`：`IrTy` 不是 `DynSend`；包上它，各函数的局部 Unit 才能从并行翻译里交回，见 `codegen_cgu`）
    pub(crate) decls: IntoDynSyncSend<BTreeMap<String, FnDecl>>,
    /// 外部静态量声明：符号 → （字节数, 是否线程局部）
    static_decls: BTreeMap<String, (u64, bool)>,
    /// 全局量定义（CGU 的 Unit 才有：从模块派生的一部分，见 [`Built`]）
    built: IntoDynSyncSend<Option<Built>>,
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

/// 占位名 `__mliruno_ph<k>x` 的 `k`
fn placeholder(s: &str) -> Option<usize> {
    s.strip_prefix(PLACEHOLDER)?.strip_suffix('x')?.parse().ok()
}

/// 局部 Unit 里匿名内存的占位名 `__mliruno_ph<k>x`（`k` 是命名的先后；末尾的 `x` 使 `ph1x` 不是 `ph12x` 的一段）
const PLACEHOLDER: &str = "__mliruno_ph";

impl<'tcx, 's> Unit<'tcx, 's> {
    pub(crate) fn new(cx: Cx<'tcx, 's>, cgu: &str, globals: Built) -> Self {
        let prefix = Some(cgu.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect());
        Unit {
            cx,
            decls: IntoDynSyncSend(BTreeMap::new()),
            static_decls: BTreeMap::new(),
            built: IntoDynSyncSend(Some(globals)),
            names: HashMap::new(),
            defined: HashSet::new(),
            pending: Vec::new(),
            section: None,
            prefix,
        }
    }

    /// 翻译单个函数用的局部 Unit：可与同一 CGU 的其他函数并行翻译，之后按原顺序 [`absorb`](Unit::absorb) 进 CGU 的 Unit
    pub(crate) fn local(cx: Cx<'tcx, 's>) -> Self {
        Unit {
            cx,
            decls: IntoDynSyncSend(BTreeMap::new()),
            static_decls: BTreeMap::new(),
            built: IntoDynSyncSend(None),
            names: HashMap::new(),
            defined: HashSet::new(),
            pending: Vec::new(),
            section: None,
            prefix: None,
        }
    }

    /// 并入一个函数的局部 Unit，并把函数 `f` 里引用的匿名内存的占位名换成 CGU 里的名字。按函数在 CGU 里的顺序调用：
    /// 匿名内存按函数里首次引用的先后在这里重新命名，与整个 CGU 串行翻译时的名字、顺序都相同
    pub(crate) fn absorb(&mut self, local: Unit<'tcx, 's>, f: &mut Built) {
        debug_assert!(local.prefix.is_none());
        let names: Vec<String> = local.pending.into_iter().map(|(_, id, alloc)| self.anon(id, alloc)).collect();
        for (sym, d) in local.decls.0 {
            self.decls.entry(sym).or_insert(d);
        }
        for (sym, d) in local.static_decls {
            self.static_decls.entry(sym).or_insert(d);
        }
        self.defined.extend(local.defined);
        if names.is_empty() {
            return;
        }
        // 引用匿名内存的只有 addressof：在原处换成用正式名字的新 op（属性不能就地改），结果的使用者跟着换
        let mut ssa = StaticSingleAssignment::new(&mut f.cfg);
        let tops: Vec<OpId> = ssa.block(ssa.cfg().top()).ops().collect();
        let ops: Vec<OpId> = tops.into_iter().flat_map(|t| ssa.op(t).preorder().collect::<Vec<_>>()).collect();
        for o in ops {
            let Some(a) = ssa.op(o).get::<AddressOfOp>() else { continue };
            let ctx = self.cx.ctx();
            let AttrData::SymbolRef(path) = ctx.attr_data(a.global_name) else { continue };
            let Some(k) = path.first().and_then(|&p| placeholder(ctx.sym_str(p))) else { continue };
            let Some(name) = names.get(k) else { continue };
            let new = ssa.create(AddressOfOp { global_name: self.cx.sym_attr(name), ..a }.to_op(ctx));
            ssa.op_mut(new).insert(At::Before(o));
            let now = ssa.op(new).results()[0];
            ssa.op_mut(o).replace(&[now]);
        }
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
        let tls = tcx.codegen_fn_attrs(def_id).flags.contains(CodegenFnAttrFlags::THREAD_LOCAL);
        let sym = tcx.symbol_name(Instance::mono(tcx, def_id)).name.to_string();
        if !self.static_decls.contains_key(&sym) {
            let ty = tcx.type_of(def_id).instantiate_identity().skip_norm_wip();
            let size = self.cx.size_of(ty).max(1);
            self.static_decls.insert(sym.clone(), (size, tls));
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
        self.decls.insert(sym.clone(), FnDecl { params, ret });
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
        // 字符串属性、符号名都存原文（打印时才转义）
        let section = self.section.as_ref().map(|s| self.cx.str_attr(s));
        let cx = self.cx;
        let global = |global_type: IrTy, value: Option<Attr>| GlobalOp {
            global_type,
            constant,
            sym_name: sym.to_string(),
            linkage: if internal { Linkage::Internal } else { Linkage::External },
            thread_local_: tls,
            value,
            alignment: Some(cx.int_attr(i128::from(a.align.bytes()), 64)),
            section: section,
            ..Default::default()
        };
        if ptrs.is_empty() {
            let op = if len == 0 { global(self.cx.bytes(1), Some(self.cx.dense_bytes(&[0]))) } else { global(self.cx.bytes(len), Some(self.cx.dense_bytes(&bytes))) };
            let built = self.built.as_mut().expect("CGU 的 Unit 才生成全局量");
            let st = op;
            built.top(&st);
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
        let elems: Vec<IrTy> = pieces
            .iter()
            .map(|p| match p {
                Piece::Bytes(s, e) => self.cx.bytes(e - s),
                Piece::Ptr(..) => self.cx.ptr(),
            })
            .collect();
        let ty = self.cx.packed(&elems);
        // 指针的去向先求好（会记下要生成的匿名内存、声明），再建初值区域
        let mut targets = Vec::new();
        for p in &pieces {
            if let Piece::Ptr(id, addend) = *p {
                targets.push((self.target(id)?, addend));
            }
        }
        let built = self.built.as_mut().expect("CGU 的 Unit 才生成全局量");
        let g = built.top(&global(ty, None));
        let b = built.add_block(g, 0);
        let res = |v: Option<ValueId>| v.expect("op 有结果");
        let mut acc = res(built.push(b, &UndefOp { res: ty, ..Default::default() }));
        let mut targets = targets.into_iter();
        for (i, p) in pieces.iter().enumerate() {
            let v = match *p {
                Piece::Bytes(s, e) => {
                    let c = ConstantOp { value: self.cx.dense_bytes(&bytes[s..e]), res: elems[i], ..Default::default() };
                    res(built.push(b, &c))
                }
                Piece::Ptr(..) => match targets.next().expect("每个指针一个去向") {
                    (Target::Symbol(name), addend) => {
                        let global_name = self.cx.sym_attr(&name);
                        let base = res(built.push(b, &AddressOfOp { global_name, res: self.cx.ptr(), ..Default::default() }));
                        if addend == 0 {
                            base
                        } else {
                            let gep = GEPOp {
                                base,
                                raw_constant_indices: self.cx.dense_array(32, &[i128::from(addend)]),
                                elem_type: self.cx.type_attr(IrTy::I8),
                                res: self.cx.ptr(),
                                ..Default::default()
                            };
                            res(built.push(b, &gep))
                        }
                    }
                    (Target::Dangling(align), addend) => {
                        let c = ConstantOp { value: self.cx.int_attr(i128::from(align.max(1) + addend), 64), res: IrTy::I64, ..Default::default() };
                        let c = res(built.push(b, &c));
                        res(built.push(b, &IntToPtrOp { arg: c, res: self.cx.ptr(), ..Default::default() }))
                    }
                },
            };
            let ins = InsertValueOp { container: acc, value: v, position: self.cx.dense_array(64, &[i as i128]), res: ty, ..Default::default() };
            acc = res(built.push(b, &ins));
        }
        built.push(b, &ReturnOp { arg: vec![acc], ..Default::default() });
        Ok(())
    }

    /// 生成所有待生成的匿名内存（生成过程中可能又引出新的），返回全部全局量与声明的文本
    pub(crate) fn finish(mut self, mut decls: Built) -> Result<(Built, Built, HashSet<String>), String> {
        while let Some((name, _, alloc)) = self.pending.pop() {
            let constant = alloc.inner().mutability.is_not();
            self.global(&name, alloc, constant, true, false)?;
        }
        // 本 CGU 没定义的才声明：函数（按符号排序）在前，静态量在后
        let mut declared = HashSet::new();
        for (sym, d) in self.decls.iter() {
            if !self.defined.contains(sym) {
                let f = LLVMFuncOp {
                    sym_name: self.cx.str_attr(sym),
                    function_type: self.cx.type_attr(self.cx.func_type(&d.params, d.ret)),
                    ..Default::default()
                };
                decls.top(&f);
                declared.insert(sym.clone());
            }
        }
        for (sym, &(size, tls)) in &self.static_decls {
            if !self.defined.contains(sym) {
                let g = GlobalOp {
                    global_type: self.cx.bytes(size as usize),
                    sym_name: sym.to_string(),
                    linkage: Linkage::External,
                    thread_local_: tls,
                    ..Default::default()
                };
                decls.top(&g);
                declared.insert(sym.clone());
            }
        }
        let globals = self.built.0.take().expect("CGU 的 Unit 有全局量那一部分");
        Ok((globals, decls, declared))
    }
}

