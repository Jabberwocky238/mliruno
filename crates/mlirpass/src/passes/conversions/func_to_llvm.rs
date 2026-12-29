//! `FuncToLlvm`：func 方言 → llvm 方言（对应 MLIR 的 `-convert-func-to-llvm`）。类型按 [`LlvmTypes`] 转。
//!
//! - `func.func` → `llvm.func`：签名里的有秩 memref 参数展开成描述符的各项（分配指针、对齐指针、偏移、各维大小、
//!   各维步长，同 MLIR 的缺省调用约定），无秩 memref 参数展开成（秩、描述符指针），入口块里再拼回描述符；
//!   多个结果打包成结构体返回；`func.varargs` 为真时是变参函数。
//! - bare-ptr 调用约定（选项 [`FuncToLlvm::bare_ptr_call_conv`] 或函数带 `llvm.bareptr`）：形状、步长、偏移全静态的
//!   有秩 memref 只传一个指针，入口块按类型里的常量拼回描述符；实参传对齐指针，返回分配指针；不支持无秩 memref。
//! - 带 `llvm.emit_c_interface` 的函数（非 bare-ptr）另生成 `_mlir_ciface_<名字>`：memref 参数按指针传，结构体结果
//!   改为第一个指针参数。函数有定义时包装函数读出描述符再调原函数；只是声明时原函数改成 `private` 并补上函数体，
//!   把描述符存到栈上再调外部的包装函数（同 MLIR `wrapForExternalCallers` / `wrapExternalFunction`）。
//! - `func.return` → `llvm.return`（多个值先打包；无秩 memref 先把描述符复制到 `malloc` 的内存里）；
//!   `func.call` / `func.call_indirect` → `llvm.call`（memref 实参拆成各项，多个结果从结构体里取出；无秩结果的描述符
//!   复制到栈上并 `free` 掉被调方 `malloc` 的那份）；`func.constant` → `llvm.mlir.addressof`。
//!
//! 任务拆分：每个函数的函数体（入口块参数、`return`、`call`）是一个任务，经 `exec` 并行（[`Split`]）；
//! 函数头（`func.func` 换成 `llvm.func`、C 包装函数）改的是模块，在全部任务归还后原地做。须跑在模块上。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attribute, Dim, Extended, MemRefType, NamedAttr, OpId, ShapedType, Str, Type, ValueId};
use mlirformat::dialects::{builtin::UnrealizedConversionCast, func, llvm};
use mlirformat::{At, SsaCfg};

use super::{Build, LlvmTypes, Split, llvm_struct, positions};
use crate::layout::is_llvm_ptr;
use crate::{Pass, PassCx, PassError};

/// func → llvm
#[derive(Debug, Default, Clone, Copy)]
pub struct FuncToLlvm {
    types: LlvmTypes,
    bare_ptr: bool,
}

impl FuncToLlvm {
    /// 按 `types` 转换类型（`index` 的位宽）
    pub fn new(types: LlvmTypes) -> Self {
        Self { types, bare_ptr: false }
    }

    /// 全部函数用 bare-ptr 调用约定（MLIR 的 `use-bare-ptr-memref-call-conv`）
    pub fn bare_ptr_call_conv(mut self, on: bool) -> Self {
        self.bare_ptr = on;
        self
    }
}

/// 用到的运行时函数（`malloc` / `free`）
type Needed = BTreeSet<&'static str>;

const BARE_PTR: &str = "llvm.bareptr";
const EMIT_C_INTERFACE: &str = "llvm.emit_c_interface";
const VARARGS: &str = "func.varargs";

impl Pass for FuncToLlvm {
    fn name(&self) -> &str {
        "convert-func-to-llvm"
    }

    /// 要把 func.func 换成 llvm.func，须在模块上跑（同 mlir-opt 的隐式 module）
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 指针位宽取模块上的 `llvm.data_layout`（同 MLIR `ConvertFuncToLLVMPass`）
        let me = Self { types: self.types.llvm_data_layout(ssa, op), ..*self };
        let this = &me;
        if ssa.op(op).is::<func::FuncOp>() {
            return Err(PassError::new(this.name(), "须跑在模块上（要把 func.func 换成 llvm.func）").at(op));
        }
        let name = this.name();
        // 调用处要知道被调函数是否 bare-ptr：先记下模块里带 `llvm.bareptr` 的函数（任务里只看得到自己的函数）
        let mut bare_fns: Vec<String> = Vec::new();
        for &r in ssa.op(op).regions() {
            for &b in ssa.region(r).blocks() {
                for o in ssa.block(b).ops() {
                    if let Some(f) = ssa.op(o).get::<func::FuncOp>()
                        && has_attr(&f.attrs, BARE_PTR)
                    {
                        bare_fns.push(f.sym_name.clone());
                    }
                }
            }
        }
        // 转换前已有的 `unrealized_conversion_cast`（转换后没人用的只删本 pass 建的，同上游的物化清理）
        let old_casts: mlircontext::IdSet<OpId> = ssa.op(op).preorder().filter(|&o| ssa.op(o).is::<UnrealizedConversionCast>()).collect();
        let needed = Split::run_with(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId], kids: Vec<Needed>| {
            let mut need = this.work(name, cx, ssa, root, skip, &bare_fns)?;
            for k in kids {
                need.extend(k);
            }
            Ok(need)
        })?;
        super::declare_runtime(cx, ssa, op, &this.types, &needed);
        loop {
            let dead: Vec<OpId> = ssa
                .op(op)
                .preorder()
                .filter(|&o| !old_casts.contains(&o) && ssa.op(o).is::<UnrealizedConversionCast>() && !ssa.op(o).results().iter().any(|&r| ssa.value(r).has_uses()))
                .collect();
            if dead.is_empty() {
                break;
            }
            for o in dead {
                ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

fn has_attr(attrs: &[NamedAttr<'_>], name: &str) -> bool {
    attrs.iter().any(|a| a.name == name)
}

/// 带类型的参数属性：签名转换时其中的类型也要转换（同 MLIR `convertArgumentAttributes`）
const TYPED_ARG_ATTRS: [&str; 4] = ["llvm.byval", "llvm.byref", "llvm.sret", "llvm.inalloca"];

/// 第 `i` 个参数的 `llvm.byval` / `llvm.byref` 给的类型（同 MLIR `filterByValRefArgAttrs`：取第一个）
fn by_val_ref<'t>(f: &'t func::FuncOp, i: usize) -> Option<&'t Type<'static>> {
    let Some(Attribute::Array(dicts)) = &f.arg_attrs else { return None };
    let Some(Attribute::Dict(d)) = dicts.get(i) else { return None };
    d.iter().find(|a| a.name == "llvm.byval" || a.name == "llvm.byref").and_then(|a| match &a.value {
        Some(Attribute::Type(t)) => Some(t),
        _ => None,
    })
}

/// 同 MLIR `MemRefDescriptor::pack` 的放入顺序（展开后的下标）：两个指针、偏移，再各维交替大小、步长
fn pack_order(rank: usize) -> impl Iterator<Item = usize> {
    (0..3).chain((0..rank).flat_map(move |i| [3 + i, 3 + rank + i]))
}

/// bare-ptr 调用约定能不能处理这个类型：不是 memref 的都行；memref 须有秩且形状、步长、偏移全静态
fn bare_ok(t: &LlvmTypes, ty: &Type<'_>) -> bool {
    if t.is_unranked_memref(ty) {
        return false;
    }
    t.memref_rank(ty).is_none() || static_layout(ty).is_some()
}

/// 类型里静态的各维大小、步长与偏移（同 MLIR `canConvertToBarePtr`：无秩、动态形状 / 步长 / 偏移为 `None`）
fn static_layout(ty: &Type<'_>) -> Option<(Vec<i64>, Vec<i64>, i64)> {
    let s = MemRefType::try_from(ty).ok()?.shaped();
    let sizes: Vec<i64> = s.shape.as_ref()?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<_>>()?;
    match s.layout() {
        Some(l) if !l.is_identity_map() => {
            let sl = s.strided()?;
            if sl.offset == Dim::DYNAMIC || sl.strides.contains(&Dim::DYNAMIC) {
                return None;
            }
            Some((sizes, sl.strides, sl.offset))
        }
        _ => {
            let mut strides = alloc::vec![0; sizes.len()];
            let mut acc = 1i64;
            for i in (0..sizes.len()).rev() {
                strides[i] = acc;
                acc = acc.saturating_mul(sizes[i]);
            }
            Some((sizes, strides, 0))
        }
    }
}

/// 是不是 `!llvm.struct<..>`
fn is_struct(ty: &Type<'_>) -> bool {
    matches!(ty, Type::Extended(e) if e.name == "llvm.struct")
}

fn linkage(kind: &str) -> Attribute<'static> {
    Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from(alloc::format!("<{kind}>"))), params: Vec::new() }), ty: None }
}

impl FuncToLlvm {
    /// 一个任务：`root` 内部（`skip` 的内部除外）的 return / call / constant 与函数体入口；`root` 本身是函数时
    /// 只做它的函数体（函数头留给外层），否则遇到的函数连头一起换
    fn work(&self, pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId], bare_fns: &[String]) -> Result<Needed, PassError> {
        let mut need = Needed::new();
        let ops = Split::ops_within(ssa, root, skip);
        let before = super::casts_before(ssa, root, skip);
        // 模块里已有的具名结构体定义（上游在 Context 里按名字唯一，转换出的同名不同体的结构体算转不了）
        let mut defs = BTreeMap::new();
        for &o in core::iter::once(&root).chain(&ops) {
            if let Some(f) = ssa.op(o).get::<func::FuncOp>() {
                llvm_struct::identified_defs(&f.function_type.to_string(), &mut defs);
            }
        }
        let mut b = Build::new(ssa, cx.dialects()).keep_old_casts(&before);
        if let Some(f) = b.ssa.op(root).get::<func::FuncOp>()
            && !self.unconvertible(&f, &defs)
        {
            self.entry(pass, &mut b, &f).map_err(|e| e.or_at(root))?;
        }
        for o in ops {
            if !b.ssa.op(o).exists() {
                continue;
            }
            let at = At::Before(o);
            if let Some(f) = b.ssa.op(o).get::<func::FuncOp>() {
                // 同 MLIR：签名里有转不了的类型（如 tf32）的函数原样留下（部分转换）
                if self.unconvertible(&f, &defs) {
                    continue;
                }
                if !skip.contains(&o) {
                    self.entry(pass, &mut b, &f).map_err(|e| e.or_at(o))?;
                }
                self.header(pass, &mut b, o, &f).map_err(|e| e.or_at(o))?;
            } else if let Some(r) = b.ssa.op(o).get::<func::Return>() {
                let bare = self.bare_ptr || self.enclosing_bare(b.ssa, o);
                if bare && !r.operands.iter().all(|&v| bare_ok(&self.types, &b.ty(v))) {
                    continue;
                }
                let mut vals = Vec::with_capacity(r.operands.len());
                for &v in &r.operands {
                    let ty = b.ty(v);
                    if self.types.is_unranked_memref(&ty) {
                        if bare {
                            return Err(PassError::new(pass, "bare-ptr 调用约定不支持无秩 memref").at(o));
                        }
                        let space = self.types.memref_space(&ty).unwrap_or(0);
                        let u = self.arg(&mut b, v, at);
                        vals.push(self.copy_unranked(&mut b, u, space, true, at, &mut need));
                    } else if bare && self.types.memref_rank(&ty).is_some() && static_layout(&ty).is_some() {
                        // 同 MLIR：bare-ptr 返回分配的指针
                        let d = self.arg(&mut b, v, at);
                        let ptr = self.types.ptr_in(self.types.memref_space(&ty).unwrap_or(0));
                        vals.push(b.value(&llvm::ExtractValueOp { container: d, position: positions(&[0]), res: b.ssa.interners().legacy_ty(&ptr), ..Default::default() }, at));
                    } else {
                        vals.push(self.arg(&mut b, v, at));
                    }
                }
                let arg = self.pack(&mut b, &vals, at).into_iter().collect();
                b.op(&llvm::ReturnOp { arg, ..Default::default() }, at);
                b.ssa.op_mut(o).erase();
            } else if let Some(c) = b.ssa.op(o).get::<func::Call>() {
                let callee_name = match &c.callee {
                    Attribute::SymbolRef(path) => path.last().map(|s| String::from(&**s)),
                    _ => None,
                };
                let bare = self.bare_ptr || callee_name.is_some_and(|n| bare_fns.contains(&n));
                let callee = Some(c.callee.clone());
                self.call(pass, &mut b, o, callee, None, &c.operands, bare, &mut need)?;
            } else if let Some(c) = b.ssa.op(o).get::<func::CallIndirect>() {
                self.call(pass, &mut b, o, None, Some(c.callee), &c.callee_operands, self.bare_ptr, &mut need)?;
            } else if let Some(c) = b.ssa.op(o).get::<func::Constant>() {
                let res = self.types.ptr();
                let h_res = b.ssa.interners().legacy_ty(&res);
                let v = b.value(&llvm::AddressOfOp { global_name: c.value.clone(), res: h_res, ..Default::default() }, at);
                let old = b.ty(b.ssa.op(o).result(0));
                let v = b.cast_to(v, &old, at);
                b.ssa.op_mut(o).replace(&[v]);
            }
        }
        // 同 MLIR applyPartialConversion：转不了的 func op 原样留下
        Ok(need)
    }

    /// 签名转不了的函数原样留下（同 MLIR 部分转换）：有没有转换规则的类型（如 tf32），或 bare-ptr 下有动态 / 无秩 memref，
    /// 或转出的具名结构体与模块里已有的同名定义（`defs`）体不同
    /// 上游在这里还会报错（无效的 `llvm.linkage`、要 C 接口的可变参数函数），但只是这个函数转不了，不算 pass 失败
    fn unconvertible(&self, f: &func::FuncOp, defs: &BTreeMap<String, String>) -> bool {
        let Some(sig) = f.function_type.function() else { return false };
        let bare = self.bare_ptr || has_attr(&f.attrs, BARE_PTR);
        if sig.inputs.iter().chain(sig.results.iter()).any(|t| !self.types.convertible(t) || (bare && !bare_ok(&self.types, t)) || llvm_struct::clashes(&self.types.convert(t), defs)) {
            return true;
        }
        let vararg = f.attrs.iter().any(|a| a.name == VARARGS && matches!(a.value, Some(Attribute::Bool(true))));
        let bad_linkage = f.attrs.iter().any(|a| &*a.name == "llvm.linkage" && !matches!(&a.value, Some(Attribute::Extended { ext, .. }) if &*ext.name == "llvm.linkage"));
        bad_linkage || (vararg && !bare && has_attr(&f.attrs, EMIT_C_INTERFACE))
    }

    /// `o` 所在的函数（`func.func` 或已换成的 `llvm.func`）带 `llvm.bareptr`
    fn enclosing_bare(&self, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        let mut cur = ssa.op(o).parent_op();
        while let Some(p) = cur {
            if ssa.op(p).is::<func::FuncOp>() || ssa.op(p).is::<llvm::LLVMFuncOp>() {
                return ssa.op(p).data().has_attr(ssa.interners(), BARE_PTR);
            }
            cur = ssa.op(p).parent_op();
        }
        false
    }

    /// 值转成转换后的类型（插转换）
    fn arg(&self, b: &mut Build<'_, '_>, v: ValueId, at: At) -> ValueId {
        let to = self.types.convert(b.ssa.value(v).ty());
        b.cast_to(v, &to, at)
    }

    fn int(&self, b: &mut Build<'_, '_>, v: i64, at: At) -> ValueId {
        let res = self.types.index();
        b.value(&llvm::ConstantOp { value: Attribute::of_int(v as i128, Type::Index), res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at)
    }

    /// 签名里的一个参数类型：有秩 memref 展开成描述符各项（bare-ptr 时为一个指针），无秩 memref 为（秩、指针）
    fn expand_input(&self, pass: &str, t: &Type<'_>, bare: bool, out: &mut Vec<Type<'static>>) -> Result<(), PassError> {
        let ty = &self.types;
        if MemRefType::try_from(t).is_ok() {
            let space = ty.memref_space(t).ok_or_else(|| PassError::new(pass, alloc::format!("memref 的地址空间转不成整数：{t}")))?;
            if bare {
                if static_layout(t).is_none() {
                    return Err(PassError::new(pass, alloc::format!("bare-ptr 调用约定只支持形状、步长、偏移全静态的有秩 memref：{t}")));
                }
                out.push(ty.ptr_in(space));
            } else if ty.is_unranked_memref(t) {
                out.extend([ty.index(), ty.ptr()]);
            } else {
                out.extend(ty.descriptor_fields_in(ty.memref_rank(t).unwrap_or(0), space));
            }
            return Ok(());
        }
        out.push(ty.convert(t));
        Ok(())
    }

    /// 签名里的一个结果类型：bare-ptr 时可转的有秩 memref 为指针，其余按类型转换（memref 为描述符）
    fn result_type(&self, pass: &str, t: &Type<'_>, bare: bool) -> Result<Type<'static>, PassError> {
        if bare && MemRefType::try_from(t).is_ok() {
            if static_layout(t).is_none() {
                return Err(PassError::new(pass, alloc::format!("bare-ptr 调用约定只支持形状、步长、偏移全静态的有秩 memref：{t}")));
            }
            return Ok(self.types.ptr_in(self.types.memref_space(t).unwrap_or(0)));
        }
        Ok(self.types.convert(t))
    }

    /// 多个值打包成结构体（`poison` + 逐个 `insertvalue`）；一个原样，没有为 `None`
    fn pack(&self, b: &mut Build<'_, '_>, vals: &[ValueId], at: At) -> Option<ValueId> {
        let tys: Vec<Type<'static>> = vals.iter().map(|&v| b.ty(v)).collect();
        let res = self.types.packed(&tys)?;
        if let [v] = vals {
            return Some(*v);
        }
        Some(self.insert_all(b, res, vals.iter().enumerate().map(|(i, &v)| (alloc::vec![i as i64], v)), at))
    }

    /// `poison` 后依次 `insertvalue`
    fn insert_all(&self, b: &mut Build<'_, '_>, ty: Type<'static>, items: impl IntoIterator<Item = (Vec<i64>, ValueId)>, at: At) -> ValueId {
        let h_res = b.ssa.interners().legacy_ty(&ty);
        let acc = b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, at);
        self.insert_all_into(b, acc, items, at)
    }

    /// 往 `acc` 里依次 `insertvalue`
    fn insert_all_into(&self, b: &mut Build<'_, '_>, mut acc: ValueId, items: impl IntoIterator<Item = (Vec<i64>, ValueId)>, at: At) -> ValueId {
        let ty = b.ty(acc);
        for (pos, v) in items {
            acc = b.value(&llvm::InsertValueOp { container: acc, value: v, position: positions(&pos), res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at);
        }
        acc
    }

    /// 同 MLIR `MemRefDescriptor::fromStaticShape`：分配 = 对齐 = `p`，偏移、大小、步长取类型里的常量
    pub(super) fn from_static_shape(&self, b: &mut Build<'_, '_>, ty: &Type<'_>, p: ValueId, at: At) -> ValueId {
        let (sizes, strides, offset) = static_layout(ty).expect("调用前已检查是静态布局");
        let rank = sizes.len();
        let desc_ty = self.types.descriptor_in(rank, self.types.memref_space(ty).unwrap_or(0));
        let mut d = self.insert_all(b, desc_ty.clone(), [(alloc::vec![0], p), (alloc::vec![1], p)], at);
        let set = |b: &mut Build<'_, '_>, d: ValueId, pos: Vec<i64>, n: i64| {
            let v = self.int(b, n, at);
            b.value(&llvm::InsertValueOp { container: d, value: v, position: positions(&pos), res: b.ssa.interners().legacy_ty(&desc_ty), ..Default::default() }, at)
        };
        d = set(b, d, alloc::vec![2], offset);
        for (i, &n) in sizes.iter().enumerate() {
            d = set(b, d, alloc::vec![3, i as i64], n);
            d = set(b, d, alloc::vec![4, i as i64], strides[i]);
        }
        d
    }

    /// 同 MLIR `copyUnrankedDescriptor`：无秩描述符 `u` 指向的有秩描述符复制一份（`to_dynamic` 为真复制到 `malloc`
    /// 的内存里，否则复制到栈上并 `free` 原来那份），返回指向新副本的无秩描述符
    fn copy_unranked(&self, b: &mut Build<'_, '_>, u: ValueId, _space: u32, to_dynamic: bool, at: At, need: &mut Needed) -> ValueId {
        let t = self.types;
        // 字节数 = 2 × 指针字节 + (1 + 2 × 秩) × index 字节（同 MLIR `UnrankedMemRefDescriptor::computeSize`）
        let one = self.int(b, 1, at);
        let two = self.int(b, 2, at);
        let index_size = self.int(b, t.index_bytes(), at);
        let pointer_size = self.int(b, t.pointer_bytes(), at);
        let h_res = b.ssa.interners().legacy_ty(&t.index());
        let mul = |b: &mut Build<'_, '_>, lhs, rhs| b.value(&llvm::MulOp { lhs, rhs, res: h_res, ..Default::default() }, at);
        let h_res = b.ssa.interners().legacy_ty(&t.index());
        let add = |b: &mut Build<'_, '_>, lhs, rhs| b.value(&llvm::AddOp { lhs, rhs, res: h_res, ..Default::default() }, at);
        let double_ptr = mul(b, two, pointer_size);
        let h_res = b.ssa.interners().legacy_ty(&t.index());
        let rank = b.value(&llvm::ExtractValueOp { container: u, position: positions(&[0]), res: h_res, ..Default::default() }, at);
        let double_rank = mul(b, two, rank);
        let inc = add(b, double_rank, one);
        let rank_bytes = mul(b, inc, index_size);
        let size = add(b, double_ptr, rank_bytes);
        let memory = if to_dynamic {
            need.insert("malloc");
            let c = b.op(&self.call_op(b.ssa.interners(), "malloc", alloc::vec![size], Some(t.ptr())), at);
            b.ssa.op(c).result(0)
        } else {
            b.value(&llvm::AllocaOp { array_size: size, elem_type: Attribute::Type(Type::int(8)), res: b.ssa.interners().legacy_ty(&t.ptr()), ..Default::default() }, at)
        };
        let h_res = b.ssa.interners().legacy_ty(&t.ptr());
        let source = b.value(&llvm::ExtractValueOp { container: u, position: positions(&[1]), res: h_res, ..Default::default() }, at);
        b.op(&llvm::MemcpyOp { dst: memory, src: source, len: size, is_volatile: Attribute::Bool(false), ..Default::default() }, at);
        if !to_dynamic {
            need.insert("free");
            b.op(&self.call_op(b.ssa.interners(), "free", alloc::vec![source], None), at);
        }
        let h_res = b.ssa.interners().legacy_ty(&t.unranked_descriptor());
        let desc = b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, at);
        let h_res = b.ssa.interners().legacy_ty(&t.index());
        let rank = b.value(&llvm::ExtractValueOp { container: u, position: positions(&[0]), res: h_res, ..Default::default() }, at);
        self.insert_all_into(b, desc, [(alloc::vec![0], rank), (alloc::vec![1], memory)], at)
    }

    /// 按名字调用的 `llvm.call`
    fn call_op(&self, itn: &mlircontext::Interners, name: &str, callee_operands: Vec<ValueId>, result: Option<Type<'static>>) -> llvm::CallOp {
        llvm::CallOp {
            callee_operands,
            callee: Some(Attribute::SymbolRef(alloc::vec![Str::from(String::from(name))])),
            op_bundle_sizes: mlircontext::Attribute::dense_i32::<usize>(&[]),
            result: result.iter().map(|t| itn.legacy_ty(t)).collect(),
            ..Default::default()
        }
    }

    /// 函数体入口：memref 参数按调用约定展开并在块开头拼回描述符，其余参数换成转换后的类型
    fn entry(&self, pass: &str, b: &mut Build<'_, '_>, f: &func::FuncOp) -> Result<(), PassError> {
        let Some(&entry) = b.ssa.region(f.body).blocks().first() else { return Ok(()) };
        let bare = self.bare_ptr || has_attr(&f.attrs, BARE_PTR);
        let t = self.types;
        let args = b.ssa.block(entry).args().to_vec();
        // 同 MLIR 的签名转换：从后往前，每个参数的拼装都插在原来的第一个 op 之前（后面参数的拼装在前）
        let head = b.ssa.block(entry).ops().next();
        let mut by_ref = Vec::new();
        for (i, a) in args.iter().enumerate().rev() {
            let old = b.ty(*a);
            let is_memref = MemRefType::try_from(&old).is_ok();
            if !is_memref {
                let to = t.convert(&old);
                match by_val_ref(f, i) {
                    // 改成指针，值等签名转换完了再读出来
                    Some(pointee) if !is_llvm_ptr(&to) => {
                        let h_ty = b.ssa.interners().legacy_ty(&t.ptr());
                        b.ssa.value_mut(*a).set_ty(h_ty);
                        by_ref.push((*a, old, t.convert(pointee)));
                    }
                    _ => b.retype_arg(*a, to),
                }
                continue;
            }
            let mut fields = Vec::new();
            self.expand_input(pass, &old, bare, &mut fields)?;
            let news: Vec<ValueId> = fields.iter().enumerate().map(|(k, ty)| { let h_ty = b.ssa.interners().legacy_ty(&ty); b.ssa.block_mut(entry).insert_arg(i + 1 + k, h_ty, None) }).collect();
            // 同 MLIR：没人用的参数不拼描述符（参数物化只在有使用者时留下）
            if !b.ssa.value(*a).has_uses() {
                b.ssa.block_mut(entry).erase_arg(i);
                continue;
            }
            let at = match head {
                Some(o) => At::Before(o),
                None => At::End(entry),
            };
            let desc = if bare {
                self.from_static_shape(b, &old, news[0], at)
            } else if t.is_unranked_memref(&old) {
                self.insert_all(b, t.unranked_descriptor(), [(alloc::vec![0], news[0]), (alloc::vec![1], news[1])], at)
            } else {
                let rank = t.memref_rank(&old).unwrap_or(0);
                let space = t.memref_space(&old).unwrap_or(0);
                self.insert_all(b, t.descriptor_in(rank, space), pack_order(rank).map(|k| (LlvmTypes::descriptor_field_pos(k, rank), news[k])), at)
            };
            let h_outputs = alloc::vec![b.ssa.interners().legacy_ty(&old)];
            let back = b.value(&UnrealizedConversionCast { inputs: alloc::vec![desc], outputs: h_outputs, ..Default::default() }, at);
            b.ssa.value_mut(*a).replace_all_uses(back);
            b.ssa.block_mut(entry).erase_arg(i);
        }
        // 同 MLIR `restoreByValRefArgumentType`：签名转换之后，在原来的第一个 op 之前（memref 参数的描述符拼装之后）
        // 依次 `llvm.load` 出改成指针的 `llvm.byval` / `llvm.byref` 参数原来的值
        let at = match head {
            Some(o) => At::Before(o),
            None => At::End(entry),
        };
        for (a, old, pointee) in by_ref.into_iter().rev() {
            let h_res = b.ssa.interners().legacy_ty(&pointee);
            let v = b.value(&llvm::LoadOp { addr: a, res: h_res, ..Default::default() }, at);
            let load = b.ssa.value(v).defining_op();
            let back = b.cast_to(v, &old, at);
            let cast = b.ssa.value(back).defining_op();
            b.ssa.value_mut(a).replace_uses_if(back, |u| Some(u.op) != load && Some(u.op) != cast);
        }
        Ok(())
    }

    /// 参数属性字典里带类型的项（[`TYPED_ARG_ATTRS`]）把类型转换掉，其余照搬
    fn arg_attr_dict(&self, d: &Attribute<'static>) -> Attribute<'static> {
        let Attribute::Dict(items) = d else { return d.clone() };
        Attribute::Dict(
            items
                .iter()
                .map(|a| match &a.value {
                    Some(Attribute::Type(ty)) if TYPED_ARG_ATTRS.contains(&&*a.name) => NamedAttr { name: a.name.clone(), value: Some(Attribute::Type(self.types.convert(ty))) },
                    _ => a.clone(),
                })
                .collect(),
        )
    }

    /// `func.func` → `llvm.func`（函数体整个搬过去）；带 `llvm.emit_c_interface` 时再生成 C 包装函数
    fn header(&self, pass: &str, b: &mut Build<'_, '_>, op: OpId, f: &func::FuncOp) -> Result<(), PassError> {
        let Some(sig) = f.function_type.function() else { return Ok(()) };
        let bare = self.bare_ptr || has_attr(&f.attrs, BARE_PTR);
        let vararg = f.attrs.iter().any(|a| a.name == VARARGS && matches!(a.value, Some(Attribute::Bool(true))));
        let mut inputs = Vec::new();
        let mut arg_counts = Vec::with_capacity(sig.inputs.len());
        for (i, t) in sig.inputs.iter().enumerate() {
            let before = inputs.len();
            self.expand_input(pass, t, bare, &mut inputs)?;
            // 同 MLIR `convertFunctionSignatureImpl`：`llvm.byval` / `llvm.byref` 参数转成一项又不是指针的，改成指针
            if inputs.len() == before + 1 && by_val_ref(f, i).is_some() && !is_llvm_ptr(&inputs[before]) {
                inputs[before] = self.types.ptr();
            }
            arg_counts.push(inputs.len() - before);
        }
        let results: Vec<Type<'static>> = sig.results.iter().map(|t| self.result_type(pass, t, bare)).collect::<Result<_, _>>()?;
        let function_type = Attribute::Type(func_type(&self.types, &inputs, &results, vararg));
        let emit_c = !bare && has_attr(&f.attrs, EMIT_C_INTERFACE);

        // 同 MLIR `lowerDiscardableAttrsForLLVMFunc`：与 llvm.func 自有属性同名的丢掉，`llvm.<自有属性>` 改成自有属性，
        // 其余照搬；带 `llvm.readnone` 的设 memory_effects 全 none
        let mut inherent = Vec::new();
        let mut discardable = Vec::new();
        for a in &f.attrs {
            if LLVM_FUNC_ATTRS.contains(&&*a.name) {
                continue;
            }
            match a.name.strip_prefix("llvm.") {
                Some(x) if LLVM_FUNC_ATTRS.contains(&x) => inherent.push(NamedAttr { name: Str::from(String::from(x)), value: a.value.clone() }),
                _ => discardable.push(a.clone()),
            }
        }
        let readnone = f.attrs.iter().any(|a| a.name == "llvm.readnone");
        let memory_effects = readnone.then(|| Attribute::Extended {
            ext: alloc::boxed::Box::new(Extended {
                name: Str::from("llvm.memory_effects"),
                body: Some(Str::from("<other = none, argMem = none, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>")),
                params: Vec::new(),
            }),
            ty: None,
        });
        // 同 MLIR `propagateFunctionArgResAttrs`：一个结果时照搬结果属性；参数属性一对一照搬，展开成多项的给空字典
        let res_attrs = if sig.results.len() == 1 { f.res_attrs.clone() } else { None };
        let arg_attrs = match &f.arg_attrs {
            Some(Attribute::Array(dicts)) => {
                let mut out = Vec::with_capacity(inputs.len());
                for (d, &n) in dicts.iter().zip(&arg_counts) {
                    if n == 1 {
                        out.push(self.arg_attr_dict(d));
                    } else {
                        out.extend((0..n).map(|_| Attribute::Dict(Vec::new())));
                    }
                }
                (!out.is_empty()).then_some(Attribute::Array(out))
            }
            _ => None,
        };
        let visibility = f.sym_visibility.as_ref().map(|v| Attribute::Str { lit: Str::from(String::from(v.as_str())), ty: None });
        // 同 MLIR `wrapExternalFunction`：只有声明的函数要补函数体去调外部的包装函数，自己改成 private
        let external = b.ssa.region(f.body).blocks().is_empty();
        if emit_c && external {
            inherent.push(NamedAttr { name: Str::from("linkage"), value: Some(linkage("private")) });
        }
        let n = b.op_with_props(
            &llvm::LLVMFuncOp {
                sym_name: Attribute::Str { lit: Str::from(f.sym_name.clone()), ty: None },
                sym_visibility: visibility.clone(),
                function_type,
                memory_effects,
                arg_attrs,
                res_attrs,
                attrs: discardable,
                ..Default::default()
            },
            inherent,
            At::Before(op),
        );
        let r = b.ssa.op(n).region(0);
        b.ssa.region_mut(f.body).splice(r, 0);
        b.ssa.op_mut(op).erase();
        if emit_c {
            self.c_wrapper(b, n, f, &sig.inputs, &inputs, &results, visibility);
        }
        Ok(())
    }

    /// 生成 `_mlir_ciface_<名字>`（同 MLIR `wrapWithCInterface`）。`n` 是换好的 `llvm.func`，`inputs` / `results` 是它的签名
    #[allow(clippy::too_many_arguments)]
    fn c_wrapper(&self, b: &mut Build<'_, '_>, n: OpId, f: &func::FuncOp, orig_in: &[Type<'_>], inputs: &[Type<'static>], results: &[Type<'static>], visibility: Option<Attribute<'static>>) {
        let t = self.types;
        // 同 MLIR `convertFunctionTypeCWrapper`：结构体结果改成第一个指针参数，memref 参数按指针传
        let packed = t.packed(results);
        let struct_result = packed.clone().filter(is_struct);
        let mut w_inputs = Vec::new();
        if struct_result.is_some() {
            w_inputs.push(t.ptr());
        }
        for o in orig_in {
            match o {
                _ if MemRefType::try_from(o).is_ok() => w_inputs.push(t.ptr()),
                _ => w_inputs.push(t.convert(o)),
            }
        }
        let w_results: Vec<Type<'static>> = if struct_result.is_some() { Vec::new() } else { packed.clone().into_iter().collect() };
        let w_type = t.func_type(&w_inputs, &w_results);
        // 同 MLIR `filterFuncAttributes` / `propagateArgResAttrs`
        let attrs: Vec<NamedAttr<'static>> = f.attrs.iter().filter(|a| !matches!(&*a.name, "llvm.linkage" | VARARGS | "llvm.readnone")).cloned().collect();
        let (arg_attrs, res_attrs) = match (&struct_result, &f.arg_attrs) {
            (None, a) => (a.clone(), f.res_attrs.clone()),
            (Some(_), Some(Attribute::Array(dicts))) => {
                let mut v = alloc::vec![Attribute::Dict(Vec::new())];
                v.extend(dicts.iter().cloned());
                (Some(Attribute::Array(v)), None)
            }
            (Some(_), _) => (None, None),
        };
        let name = alloc::format!("_mlir_ciface_{}", f.sym_name);
        let w = b.op(
            &llvm::LLVMFuncOp {
                sym_name: Attribute::Str { lit: Str::from(name.clone()), ty: None },
                sym_visibility: visibility,
                function_type: Attribute::Type(w_type),
                arg_attrs,
                res_attrs,
                attrs,
                ..Default::default()
            },
            At::After(n),
        );
        let original_is_external = b.ssa.region(b.ssa.op(n).region(0)).blocks().is_empty();
        if !original_is_external {
            // 同 MLIR `wrapForExternalCallers`：读出描述符、拆开，调原函数，结构体结果写回第一个参数
            let r = b.ssa.op(w).region(0);
            let blk = b.ssa.region_mut(r).add_block();
            let wargs: Vec<ValueId> = w_inputs.iter().map(|ty| { let h_ty = b.ssa.interners().legacy_ty(&ty); b.ssa.block_mut(blk).add_arg(h_ty, None) }).collect();
            let at = At::End(blk);
            let off = usize::from(struct_result.is_some());
            let mut args = Vec::new();
            for (i, o) in orig_in.iter().enumerate() {
                let a = wargs[i + off];
                if t.is_unranked_memref(o) {
                    let h_res = b.ssa.interners().legacy_ty(&t.unranked_descriptor());
                    let loaded = b.value(&llvm::LoadOp { addr: a, res: h_res, ..Default::default() }, at);
                    args.push(b.value(&llvm::ExtractValueOp { container: loaded, position: positions(&[0]), res: b.ssa.interners().legacy_ty(&t.index()), ..Default::default() }, at));
                    args.push(b.value(&llvm::ExtractValueOp { container: loaded, position: positions(&[1]), res: b.ssa.interners().legacy_ty(&t.ptr()), ..Default::default() }, at));
                } else if let Some(rank) = t.memref_rank(o) {
                    let space = t.memref_space(o).unwrap_or(0);
                    let h_res = b.ssa.interners().legacy_ty(&t.descriptor_in(rank, space));
                    let loaded = b.value(&llvm::LoadOp { addr: a, res: h_res, ..Default::default() }, at);
                    for (k, ty) in t.descriptor_fields_in(rank, space).into_iter().enumerate() {
                        args.push(b.value(&llvm::ExtractValueOp { container: loaded, position: positions(&LlvmTypes::descriptor_field_pos(k, rank)), res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at));
                    }
                } else {
                    args.push(a);
                }
            }
            let c = b.op(&self.call_op(b.ssa.interners(), &f.sym_name, args, packed.clone()), at);
            match &struct_result {
                Some(_) => {
                    let v = b.ssa.op(c).result(0);
                    b.op(&llvm::StoreOp { value: v, addr: wargs[0], ..Default::default() }, at);
                    b.op(&llvm::ReturnOp::default(), at);
                }
                None => {
                    let arg = b.ssa.op(c).results().to_vec();
                    b.op(&llvm::ReturnOp { arg, ..Default::default() }, at);
                }
            }
            return;
        }
        // 同 MLIR `wrapExternalFunction`：原函数改成 private 并补上函数体，描述符存到栈上调外部的包装函数
        let r = b.ssa.op(n).region(0);
        let blk = b.ssa.region_mut(r).add_block();
        let nargs: Vec<ValueId> = inputs.iter().map(|ty| { let h_ty = b.ssa.interners().legacy_ty(&ty); b.ssa.block_mut(blk).add_arg(h_ty, None) }).collect();
        let at = At::End(blk);
        let mut args = Vec::new();
        if let Some(st) = &struct_result {
            let one = self.int(b, 1, at);
            args.push(b.value(&llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(st.clone()), res: b.ssa.interners().legacy_ty(&t.ptr()), ..Default::default() }, at));
        }
        let mut rest = &nargs[..];
        for o in orig_in {
            let is_memref = MemRefType::try_from(o).is_ok();
            if !is_memref {
                args.push(rest[0]);
                rest = &rest[1..];
                continue;
            }
            let (packed_desc, k) = if t.is_unranked_memref(o) {
                (self.insert_all(b, t.unranked_descriptor(), [(alloc::vec![0], rest[0]), (alloc::vec![1], rest[1])], at), 2)
            } else {
                let rank = t.memref_rank(o).unwrap_or(0);
                let space = t.memref_space(o).unwrap_or(0);
                let k = 3 + 2 * rank;
                (self.insert_all(b, t.descriptor_in(rank, space), pack_order(rank).map(|j| (LlvmTypes::descriptor_field_pos(j, rank), rest[j])), at), k)
            };
            rest = &rest[k..];
            let one = self.int(b, 1, at);
            let ty = b.ty(packed_desc);
            let h_res = b.ssa.interners().legacy_ty(&t.ptr());
            let p = b.value(&llvm::AllocaOp { array_size: one, elem_type: Attribute::Type(ty), res: h_res, ..Default::default() }, at);
            b.op(&llvm::StoreOp { value: packed_desc, addr: p, ..Default::default() }, at);
            args.push(p);
        }
        let first = args.first().copied();
        let c = b.op(&self.call_op(b.ssa.interners(), &name, args, w_results.first().cloned()), at);
        match (&struct_result, first) {
            (Some(st), Some(p)) => {
                let h_res = b.ssa.interners().legacy_ty(&st);
                let v = b.value(&llvm::LoadOp { addr: p, res: h_res, ..Default::default() }, at);
                b.op(&llvm::ReturnOp { arg: alloc::vec![v], ..Default::default() }, at);
            }
            _ => {
                let arg = b.ssa.op(c).results().to_vec();
                b.op(&llvm::ReturnOp { arg, ..Default::default() }, at);
            }
        }
    }

    /// `func.call` / `call_indirect` → `llvm.call`：实参转类型（memref 按调用约定拆开），结果从打包里取出再转回原类型
    #[allow(clippy::too_many_arguments)]
    fn call(&self, pass: &str, b: &mut Build<'_, '_>, op: OpId, callee: Option<Attribute<'static>>, fptr: Option<ValueId>, operands: &[ValueId], bare: bool, need: &mut Needed) -> Result<(), PassError> {
        let t = self.types;
        let at = At::Before(op);
        // 同 MLIR：bare-ptr 下实参 / 结果有动态 / 无秩 memref 的调用转不了，原样留下
        if bare && !operands.iter().map(|&v| b.ty(v)).chain(b.ssa.op(op).results().iter().map(|&v| b.ty(v))).all(|ty| bare_ok(&t, &ty)) {
            return Ok(());
        }
        let mut callee_operands = Vec::new();
        if let Some(p) = fptr {
            let ptr = t.ptr();
            callee_operands.push(b.cast_to(p, &ptr, at));
        }
        for &v in operands {
            let ty = b.ty(v);
            if t.is_unranked_memref(&ty) {
                if bare {
                    return Err(PassError::new(pass, "bare-ptr 调用约定不支持无秩 memref").at(op));
                }
                let u = self.arg(b, v, at);
                callee_operands.push(b.value(&llvm::ExtractValueOp { container: u, position: positions(&[0]), res: b.ssa.interners().legacy_ty(&t.index()), ..Default::default() }, at));
                callee_operands.push(b.value(&llvm::ExtractValueOp { container: u, position: positions(&[1]), res: b.ssa.interners().legacy_ty(&t.ptr()), ..Default::default() }, at));
            } else if let Some(rank) = t.memref_rank(&ty) {
                let space = t.memref_space(&ty).unwrap_or(0);
                let d = self.arg(b, v, at);
                if bare {
                    // 同 MLIR `promoteOperands`：bare-ptr 只传对齐指针
                    callee_operands.push(b.value(&llvm::ExtractValueOp { container: d, position: positions(&[1]), res: b.ssa.interners().legacy_ty(&t.ptr_in(space)), ..Default::default() }, at));
                    continue;
                }
                for (k, ft) in t.descriptor_fields_in(rank, space).into_iter().enumerate() {
                    callee_operands.push(b.value(&llvm::ExtractValueOp { container: d, position: positions(&LlvmTypes::descriptor_field_pos(k, rank)), res: b.ssa.interners().legacy_ty(&ft), ..Default::default() }, at));
                }
            } else {
                callee_operands.push(self.arg(b, v, at));
            }
        }
        let olds = b.ssa.op(op).results().to_vec();
        let old_tys: Vec<Type<'static>> = olds.iter().map(|&v| b.ty(v)).collect();
        let res_tys: Vec<Type<'static>> = old_tys.iter().map(|ty| self.result_type(pass, ty, bare)).collect::<Result<_, _>>().map_err(|e: PassError| e.at(op))?;
        let packed = t.packed(&res_tys);
        let h_result = packed.iter().map(|t| b.ssa.interners().legacy_ty(t)).collect();
        let c = b.op(
            &llvm::CallOp {
                callee_operands,
                callee,
                op_bundle_sizes: mlircontext::Attribute::dense_i32::<usize>(&[]),
                result: h_result,
                ..Default::default()
            },
            at,
        );
        // 同 MLIR `CallOpLowering`：原调用上的（可丢弃）属性照搬
        let extra = b.ssa.op(op).attrs().to_vec();
        b.ssa.op_mut(c).attrs_mut().extend(extra);
        let mut news = Vec::with_capacity(olds.len());
        match res_tys.len() {
            0 => {}
            1 => news.push(b.ssa.op(c).result(0)),
            _ => {
                let s = b.ssa.op(c).result(0);
                for (i, ty) in res_tys.iter().enumerate() {
                    news.push(b.value(&llvm::ExtractValueOp { container: s, position: positions(&[i as i64]), res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at));
                }
            }
        }
        // 同 MLIR：bare-ptr 的 memref 结果按静态形状拼回描述符；无秩结果复制到栈上
        for (new, old_ty) in news.iter_mut().zip(&old_tys) {
            if bare && t.memref_rank(old_ty).is_some() {
                *new = self.from_static_shape(b, old_ty, *new, at);
            } else if t.is_unranked_memref(old_ty) {
                let space = t.memref_space(old_ty).unwrap_or(0);
                *new = self.copy_unranked(b, *new, space, false, at, need);
            }
        }
        let vs: Vec<ValueId> = olds
            .iter()
            .zip(news)
            .map(|(&old, new)| {
                let ty = b.ty(old);
                b.cast_to(new, &ty, at)
            })
            .collect();
        b.ssa.op_mut(op).replace(&vs);
        Ok(())
    }
}

/// `!llvm.func<ret (args.., ...)>`：没有结果为 `void`，多个结果打包成结构体；`vararg` 时末尾加 `...`
fn func_type(t: &LlvmTypes, inputs: &[Type<'static>], results: &[Type<'static>], vararg: bool) -> Type<'static> {
    if !vararg {
        return t.func_type(inputs, results);
    }
    let mut args: Vec<String> = inputs.iter().map(alloc::string::ToString::to_string).collect();
    args.push(String::from("..."));
    let ret = t.packed(results).map_or_else(|| String::from("void"), |r| alloc::string::ToString::to_string(&r));
    mlirformat::Cursor::fixed_type(&alloc::format!("!llvm.func<{ret} ({})>", args.join(", ")))
}

/// MLIR `LLVMFuncOp::getAttributeNames()`
const LLVM_FUNC_ATTRS: &[&str] = &[
    "sym_name", "sym_visibility", "function_type", "linkage", "dso_local", "CConv", "comdat", "convergent", "personality", "garbageCollector",
    "passthrough", "arg_attrs", "res_attrs", "function_entry_count", "memory_effects", "visibility_", "arm_streaming", "arm_locally_streaming",
    "arm_streaming_compatible", "arm_new_za", "arm_in_za", "arm_out_za", "arm_inout_za", "arm_preserves_za", "section", "unnamed_addr", "alignment",
    "vscale_range", "frame_pointer", "target_cpu", "tune_cpu", "reciprocal_estimates", "prefer_vector_width", "target_features",
    "no_signed_zeros_fp_math", "denormal_fpenv", "fp_contract", "instrument_function_entry", "instrument_function_exit", "no_inline",
    "always_inline", "inline_hint", "no_unwind", "will_return", "noreturn", "optimize_none", "returns_twice", "hot", "cold", "noduplicate",
    "no_caller_saved_registers", "nocallback", "modular_format", "nobuiltins", "allocsize", "optsize", "minsize", "save_reg_params",
    "zero_call_used_regs", "default_func_attrs", "vec_type_hint", "work_group_size_hint", "reqd_work_group_size", "intel_reqd_sub_group_size",
    "uwtable_kind", "use_sample_profile",
];
