//! `ConstantCopyElim`（`llvm-const-copy-elim`，同 LLVM InstCombine 的 `isOnlyCopiedFromConstantMemory`）：`llvm.alloca` 只被
//! 从同一个 `constant` 全局量整块复制进来（`memcpy`，内建或调用同名库函数），其余用处只是读（经 `getelementptr`，下标可以
//! 是变量）时，把它换成那个全局量的地址，删掉复制、`lifetime` 标记与 alloca 本身。
//!
//! Rust 的 `const` 数组（如字节分类表）按值用时常被整块拷到栈上再按下标读；换掉后栈帧变小、省掉每次的整块复制。
//! 要看模块里的全局量是不是 `constant`，只在模块层跑（各函数依次处理）。
//!
//! 同一层还做常量全局量的去虚化（LLVM 的 `ConstantFoldLoadFromConstPtr` + 调用提升）：
//! - 从 `constant` 全局量（初始化区域是 `insertvalue` 链拼出的 packed 结构体，即 Rust 的 vtable）的常量偏移处读指针，
//!   那个字段是 `addressof @f` 时，读换成 `addressof @f`；
//! - 被调者是 `addressof @f`（`@f` 是函数）的间接调用换成直接调用 `llvm.call @f`。
//!
//! `&mut dyn FnMut` 的闭包（hashbrown 探测循环里的键比较）内联进来后 vtable 地址就是常量，这样换成直接调用后
//! 下一轮内联再把闭包展开。
//!
//! 还有查表比较（LLVM InstCombine 的 `foldCmpLoadFromIndexedGlobal`）：`icmp p (zext / sext? (load @表[i])), C`，表是整数数组的
//! `constant` 全局量，表里每一项比出来都一样时换成那个常量（inflate 用 `HUFFLEN_ORDER[i]` 当下标的越界检查：表里都 < 19）。
//!
//! 以及从整数数组的 `constant` 全局量的常量偏移处读整数（`ConstantFoldLoadFromConstPtr`）：读换成常量。定长的字符串比较
//! 就地展开后（`match name { "eax" => .. }`），字面量那一侧的读就是这样的——原来每个候选都要取字面量的地址再读出来。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::ConstQuery;
use mlirformat::dialects::{builtin, llvm};
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::Build;

use crate::analysis::{decompose, uses_of, UseKind};
use crate::layout::{agg, is_llvm_ptr, size_align, struct_layout, Agg, LlvmLayout, P64};
use crate::{Pass, PassCx, PassError};

/// 只从常量全局量复制来的 alloca 换成全局量
#[derive(Default)]
pub struct ConstantCopyElim {
    loads_only: bool,
}

impl ConstantCopyElim {
    pub fn new() -> Self {
        Self::default()
    }

    /// 只把常量全局量的读折成常量，别的不做（管线靠后补跑的那一次：只为刚展开的字符串比较）
    pub fn loads_only(mut self) -> Self {
        self.loads_only = true;
        self
    }
}

/// 符号引用里的名字
fn sym(ctx: &Context, a: Attr) -> Option<String> {
    match ctx.attr_data(a) {
        AttrData::SymbolRef(path) if path.len() == 1 => Some(String::from(ctx.sym_str(path[0]))),
        _ => None,
    }
}


/// alloca 的字节数（元素是 `i8`、个数是常量时）
fn alloca_bytes(ssa: &StaticSingleAssignment<'_>, a: &llvm::AllocaOp) -> Option<u64> {
    let ctx = ssa.ctx();
    matches!(ctx.attr_data(a.elem_type), AttrData::Type(t) if *t == Ty::I8).then_some(())?;
    ssa.const_u64(a.array_size)
}

/// 常量全局量 `g`（packed 结构体、初始化区域是从 `undef` / `zero` 起的 `insertvalue` 链）里是 `addressof @f` 的字段：
/// （字节偏移，`f`）。别的形状给空表
fn pointer_fields(ssa: &StaticSingleAssignment<'_>, g: OpId) -> Vec<(i64, String)> {
    let ctx = ssa.ctx();
    let mut out = Vec::new();
    let Some(gl) = ssa.op(g).get::<llvm::GlobalOp>().filter(|g| g.constant) else { return out };
    // 初始化要是最终的（同 LLVM 的 hasDefinitiveInitializer）：可被别处替换的链接方式不做
    let lk = match &gl.linkage {
        AttrData::Extended { ext, .. } => ext.body.as_deref().unwrap_or("").to_string(),
        _ => String::new(),
    };
    if ["weak", "linkonce", "common", "available_externally", "extern_weak"].iter().any(|k| lk.contains(k)) {
        return out;
    }
    let Some(Agg::Struct { packed: true, fields }) = agg(ctx, gl.global_type) else { return out };
    let l = LlvmLayout::<P64>::new();
    let Some(lay) = struct_layout(&fields, true, |f| size_align(ctx, &l, *f)) else { return out };
    let Some(&b) = ssa.region(gl.initializer).blocks().first() else { return out };
    let Some(ret) = ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<llvm::ReturnOp>()) else { return out };
    let Some(&last) = ret.arg.first() else { return out };
    let mut v = last;
    // 从最后一次 insertvalue 往回走；同一字段只认最后写的那次
    let mut seen = BTreeSet::new();
    while let Some(iv) = ssa.value(v).defining::<llvm::InsertValueOp>() {
        let AttrData::DenseArray { values, .. } = ctx.attr_data(iv.position) else { return Vec::new() };
        let [i] = &values[..] else { return Vec::new() };
        let Some(i) = usize::try_from(*i).ok().filter(|&i| i < fields.len()) else { return Vec::new() };
        if seen.insert(i) && is_llvm_ptr(fields[i]) {
            if let Some(f) = ssa.value(iv.value).defining::<llvm::AddressOfOp>().and_then(|a| sym(ctx, a.global_name)) {
                out.push((lay.offsets[i] as i64, f));
            }
        }
        v = iv.container;
    }
    out
}

/// 见模块文档的去虚化：常量全局量里的函数指针字段的读换成 `addressof`，被调者是 `addressof` 函数的间接调用换成直接调用
fn devirtualize(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, all: &[OpId]) {
    let ctx = cx.ctx();
    let mut table: BTreeMap<String, Vec<(i64, String)>> = BTreeMap::new();
    let mut funcs: BTreeSet<String> = BTreeSet::new();
    for &o in all {
        if let Some(name) = llvm::LLVMFuncOp::sym_name_of(ssa, o) {
            if let AttrData::Str { text: lit, .. } = ctx.attr_data(name) {
                funcs.insert(String::from(ctx.sym_str(*lit)));
            }
        } else if let Some(g) = ssa.op(o).get::<llvm::GlobalOp>() {
            let fs = pointer_fields(ssa, o);
            if !fs.is_empty() {
                table.insert(g.sym_name.clone(), fs);
            }
        }
    }
    if table.is_empty() {
        return;
    }
    // 读：地址 = addressof @g + 常量偏移，读一个指针
    for &o in all {
        let Some(addr) = llvm::LoadOp::addr_of(ssa, o) else { continue };
        let res = ssa.op(o).results()[0];
        if !is_llvm_ptr(ssa.value(res).ty()) {
            continue;
        }
        let (base, off) = decompose(ssa, addr);
        let Some(g) = ssa.value(base).defining::<llvm::AddressOfOp>().and_then(|a| sym(ctx, a.global_name)) else { continue };
        let Some(f) = table.get(&g).and_then(|fs| fs.iter().find(|(x, _)| *x == off)).map(|(_, f)| f.clone()) else { continue };
        if ssa.op(o).get::<llvm::LoadOp>().is_none_or(|l| l.volatile_ || l.ordering.is_some_and(|x| x != llvm::AtomicOrdering::NotAtomic)) {
            continue;
        }
        let a = llvm::AddressOfOp { global_name: ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&f)]).into())), res: ssa.value(res).ty(), ..Default::default() };
        let new = Build::new(ssa, cx.dialects()).value(&a, At::Before(o));
        ssa.value_mut(res).replace_all_uses(new);
        ssa.op_mut(o).erase();
    }
    // 间接调用：第一个被调者操作数是 addressof 一个函数
    for &o in all {
        if !ssa.op(o).exists() {
            continue;
        }
        let Some(&[fp, ..]) = llvm::CallOp::callee_operands_of(ssa, o) else { continue };
        if llvm::CallOp::callee_of(ssa, o).is_some() || llvm::CallOp::var_callee_type_of(ssa, o).is_some() {
            continue;
        }
        let Some(f) = ssa.value(fp).defining::<llvm::AddressOfOp>().and_then(|a| sym(ctx, a.global_name)).filter(|f| funcs.contains(f)) else { continue };
        let Some(mut d) = ssa.op(o).get::<llvm::CallOp>() else { continue };
        d.callee = Some(ctx.attr(AttrData::SymbolRef((alloc::vec![ctx.sym(&f)]).into())));
        d.callee_operands.remove(0);
        let new = Build::new(ssa, cx.dialects()).op(&d, At::Before(o));
        let (olds, news) = (ssa.op(o).results().to_vec(), ssa.op(new).results().to_vec());
        for (x, y) in olds.into_iter().zip(news) {
            ssa.value_mut(x).replace_all_uses(y);
        }
        ssa.op_mut(o).erase();
    }
}

/// 整数数组常量全局量的各项（`dense<[..]> : tensor<N x iK>` 或 `dense<v>`）：（位宽 K, 各项的低 K 位）
fn int_table(ctx: &Context, g: &llvm::GlobalOp) -> Option<(u32, Vec<u64>)> {
    let Some(AttrData::Builtin { name, body, ty: Some(TypeData::Shaped(sh)) }) = g.value.map(|x| ctx.attr_data(x)) else { return None };
    if ctx.sym_str(*name) != "dense" || sh.kind != mlircontext::ShapedKind::Tensor {
        return None;
    }
    let [mlircontext::Dim::Static(n)] = sh.shape.as_deref()? else { return None };
    let n = n;
    let TypeData::Integer { width: k, .. } = *sh.elem else { return None };
    if !(1..=64).contains(&k) {
        return None;
    }
    let m = if k == 64 { u64::MAX } else { (1u64 << k) - 1 };
    let inner = body.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
    let parse = |t: &str| -> Option<u64> { t.trim().parse::<i64>().ok().map(|v| v as u64 & m).or_else(|| t.trim().parse::<u64>().ok().map(|v| v & m)) };
    let vals: Vec<u64> = match inner.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
        Some(list) => list.split(',').map(parse).collect::<Option<Vec<_>>>()?,
        None => alloc::vec![parse(inner)?; usize::try_from(n).ok()?],
    };
    (vals.len() as i64 == n).then_some((k, vals))
}

/// 模块里各个整数数组的 `constant` 全局量：名字 →（位宽, 各项）
fn int_tables(ssa: &StaticSingleAssignment<'_>, all: &[OpId]) -> BTreeMap<String, (u32, Vec<u64>)> {
    let ctx = ssa.ctx();
    all.iter().filter_map(|&o| ssa.op(o).get::<llvm::GlobalOp>()).filter(|g| g.constant).filter_map(|g| Some((g.sym_name.clone(), int_table(ctx, &g)?))).collect()
}

/// 从整数数组常量全局量的常量偏移处读整数（不超过 64 位、整字节）：换成常量（见模块说明）。按小端拼
fn fold_const_loads(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, all: &[OpId]) {
    let ctx = cx.ctx();
    let tables = int_tables(ssa, all);
    if tables.is_empty() {
        return;
    }
    for &o in all {
        let Some(ld) = ssa.op(o).get::<llvm::LoadOp>().filter(|l| !l.volatile_ && l.ordering.is_none_or(|x| x == llvm::AtomicOrdering::NotAtomic)) else { continue };
        let res = ssa.op(o).results()[0];
        let TypeData::Integer { width: w, .. } = ctx.ty_data(ssa.value(res).ty()) else { continue };
        let (base, off) = decompose(ssa, ld.addr);
        let Some((k, vals)) = ssa.value(base).defining::<llvm::AddressOfOp>().and_then(|a| sym(ctx, a.global_name)).and_then(|g| tables.get(&g)) else { continue };
        if w % 8 != 0 || w > &64 || k % 8 != 0 {
            continue;
        }
        // 第 i 个字节：所在的项里从低到高
        let (each, n) = (u64::from(k / 8), u64::from(w / 8));
        let Some(off) = u64::try_from(off).ok().filter(|&x| x.checked_add(n).is_some_and(|end| end <= vals.len() as u64 * each)) else { continue };
        let byte = |i: u64| (vals[(i / each) as usize] >> (8 * (i % each))) & 0xff;
        let v = (0..n).fold(0u64, |acc, i| acc | byte(off + i) << (8 * i));
        // 按有符号写（`i8` 的 200 写成 -56），同常量层读回的约定
        let signed = ((v << (64 - w)) as i64) >> (64 - w);
        let ty = ssa.value(res).ty().clone();
        let c = llvm::ConstantOp { value: ctx.attr(AttrData::int(signed.into(), Some(ty))), res: ssa.value(res).ty(), ..Default::default() };
        let new = Build::new(ssa, cx.dialects()).value(&c, At::Before(o));
        ssa.value_mut(res).replace_all_uses(new);
        ssa.op_mut(o).erase();
    }
}

/// 查表比较折成常量（见模块说明）
fn fold_table_compares(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, all: &[OpId]) {
    let ctx = cx.ctx();
    use llvm::ICmpPredicate as P;
    let tables = int_tables(ssa, all);
    if tables.is_empty() {
        return;
    }
    for &o in all {
        let Some(c) = ssa.op(o).get::<llvm::ICmpOp>() else { continue };
        let Some(rc) = ssa.const_u64(c.rhs) else { continue };
        let TypeData::Integer { width: w, .. } = ctx.ty_data(ssa.value(c.lhs).ty()) else { continue };
        // 左边：可选的 zext / sext，再是从表里按一个动态下标读的
        let (x, ext) = match (ssa.value(c.lhs).defining::<llvm::ZExtOp>(), ssa.value(c.lhs).defining::<llvm::SExtOp>()) {
            (Some(z), _) => (z.arg, Some(false)),
            (_, Some(z)) => (z.arg, Some(true)),
            _ => (c.lhs, None),
        };
        let Some(ld) = ssa.value(x).defining::<llvm::LoadOp>().filter(|l| !l.volatile_) else { continue };
        let Some(g) = ssa.value(ld.addr).defining::<llvm::GEPOp>() else { continue };
        let Some(t) = ssa.value(g.base).defining::<llvm::AddressOfOp>().and_then(|a| sym(ctx, a.global_name)) else { continue };
        let Some((k, vals)) = tables.get(&t) else { continue };
        let TypeData::Integer { width: lw, .. } = ctx.ty_data(ssa.value(x).ty()) else { continue };
        let esize = match ctx.attr_data(g.elem_type) {
            AttrData::Type(et) => crate::layout::size_of(ctx, &LlvmLayout::<P64>::new(), *et),
            _ => None,
        };
        if lw != *k || g.dynamic_indices.len() != 1 || esize != Some(u64::from(k / 8).max(1)) || k % 8 != 0 {
            continue;
        }
        let AttrData::DenseArray { values, .. } = ctx.attr_data(g.raw_constant_indices) else { continue };
        if values.len() != 1 {
            continue;
        }
        // 每一项扩展到比较的位宽再比
        let wm = if w >= &64 { u64::MAX } else { (1u64 << w) - 1 };
        let sx = |v: u64, from: u32| -> i64 { if from >= 64 { v as i64 } else { ((v << (64 - from)) as i64) >> (64 - from) } };
        let widen = |v: u64| -> u64 {
            match ext {
                Some(true) => sx(v, *k) as u64 & wm,
                _ => v & wm,
            }
        };
        let eval = |a: u64| -> bool {
            let (sa, sb) = (sx(a, *w), sx(rc & wm, *w));
            let (ua, ub) = (a, rc & wm);
            match c.predicate {
                P::Eq => ua == ub,
                P::Ne => ua != ub,
                P::Ult => ua < ub,
                P::Ule => ua <= ub,
                P::Ugt => ua > ub,
                P::Uge => ua >= ub,
                P::Slt => sa < sb,
                P::Sle => sa <= sb,
                P::Sgt => sa > sb,
                P::Sge => sa >= sb,
            }
        };
        let mut res = vals.iter().map(|&v| eval(widen(v)));
        let Some(first) = res.next() else { continue };
        if !res.all(|r| r == first) {
            continue;
        }
        let h1 = mlircontext::Ty::I1;
        let k1 = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: ctx.attr(AttrData::Bool(first)), res: h1, ..Default::default() }, At::Before(o));
        let r = ssa.op(o).results()[0];
        ssa.value_mut(r).replace_all_uses(k1);
        ssa.op_mut(o).erase();
    }
}

impl Pass for ConstantCopyElim {
    fn name(&self) -> &str {
        "llvm-const-copy-elim"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ssa.op(op).is::<builtin::ModuleOp>() {
            return Ok(());
        }
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        if self.loads_only {
            fold_const_loads(cx, ssa, &all);
            return Ok(());
        }
        let consts: BTreeSet<String> = all.iter().filter_map(|&o| ssa.op(o).get::<llvm::GlobalOp>()).filter(|g| g.constant).map(|g| g.sym_name.clone()).collect();
        devirtualize(cx, ssa, &all);
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        fold_table_compares(cx, ssa, &all);
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        fold_const_loads(cx, ssa, &all);
        // 去虚化删过读与调用：重新收集
        let all: Vec<OpId> = ssa.op(op).preorder().collect();
        if consts.is_empty() {
            return Ok(());
        }
        let allocas: Vec<OpId> = all.into_iter().filter(|&o| ssa.op(o).is::<llvm::AllocaOp>()).collect();
        for a in allocas {
            let Some(al) = ssa.op(a).get::<llvm::AllocaOp>() else { continue };
            let Some(size) = alloca_bytes(ssa, &al) else { continue };
            let root = ssa.op(a).results()[0];
            // 看全部用处：从同一个常量全局量整块复制进来的、读、getelementptr、lifetime
            let (mut copies, mut lifetimes) = (Vec::new(), Vec::new());
            let mut global: Option<(String, ValueId)> = None;
            let mut ok = true;
            for u in uses_of(ssa, root, &LlvmLayout::<P64>::new()) {
                match u.kind {
                    UseKind::Copy { dst: true, other, len, volatile: false, moved: false, .. } if u.ptr == root => {
                        let src = ssa.value(other).defining::<llvm::AddressOfOp>().and_then(|g| sym(ctx, g.global_name));
                        let good = ssa.const_u64(len) == Some(size) && src.as_ref().is_some_and(|g| consts.contains(g));
                        let same = global.is_none() || matches!((&global, &src), (Some((g, _)), Some(n)) if g == n);
                        if !good || !same {
                            ok = false;
                            break;
                        }
                        if global.is_none() {
                            global = src.map(|g| (g, other));
                        }
                        copies.push(u.op);
                    }
                    UseKind::Load { volatile: false, .. } | UseKind::Gep => {}
                    UseKind::Lifetime => lifetimes.push(u.op),
                    _ => {
                        ok = false;
                        break;
                    }
                }
            }
            let Some((_, src)) = global.filter(|_| ok && !copies.is_empty()) else { continue };
            // 换成全局量的地址（在 alloca 处新建一个 addressof，支配全部用处）
            let addr = ssa.value(src).defining::<llvm::AddressOfOp>().expect("上面认过");
            let new = Build::new(ssa, cx.dialects()).value(&addr, At::Before(a));
            for o in copies {
                for &r in &ssa.op(o).results().to_vec() {
                    ssa.value_mut(r).replace_all_uses(new);
                }
                ssa.op_mut(o).erase();
            }
            for o in lifetimes {
                ssa.op_mut(o).erase();
            }
            ssa.value_mut(root).replace_all_uses(new);
            ssa.op_mut(a).erase();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(ctx: &Context, src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(ConstantCopyElim::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 常量表整块拷到栈上再按下标读：直接读表；从可写的全局量拷的不动
    #[test]
    fn copy_from_constant_table() {
        let src = r#"module {
  llvm.mlir.global internal constant @tab(dense<1> : tensor<4xi8>) : !llvm.array<4 x i8>
  llvm.mlir.global internal @var(dense<1> : tensor<4xi8>) : !llvm.array<4 x i8>
  llvm.func @memcpy(!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
  llvm.func @f(%i: i64) -> i8 {
    %c4 = llvm.mlir.constant(4 : i64) : i64
    %a = llvm.alloca %c4 x i8 : (i64) -> !llvm.ptr
    %t = llvm.mlir.addressof @tab : !llvm.ptr
    %r = llvm.call @memcpy(%a, %t, %c4) : (!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
    %p = llvm.getelementptr %a[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %x = llvm.load %p : !llvm.ptr -> i8
    llvm.return %x : i8
  }
  llvm.func @g(%i: i64) -> i8 {
    %c4 = llvm.mlir.constant(4 : i64) : i64
    %a = llvm.alloca %c4 x i8 : (i64) -> !llvm.ptr
    %t = llvm.mlir.addressof @var : !llvm.ptr
    %r = llvm.call @memcpy(%a, %t, %c4) : (!llvm.ptr, !llvm.ptr, i64) -> !llvm.ptr
    %p = llvm.getelementptr %a[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %x = llvm.load %p : !llvm.ptr -> i8
    llvm.return %x : i8
  }
}
"#;
        let out = run(src);
        let f = out.split("llvm.func @g").next().unwrap();
        assert!(!f.contains("alloca") && !f.contains("llvm.call @memcpy"), "{out}");
        let g = out.split("llvm.func @g").nth(1).unwrap();
        assert!(g.contains("alloca") && g.contains("llvm.call @memcpy"), "{out}");
    }

    /// `&dyn Fn` 调用（vtable 是 packed 结构体常量）：读函数指针换成 addressof，间接调用换成直接调用；可写的全局量不动
    #[test]
    fn devirtualize_vtable_call() {
        let src = r#"module {
  llvm.func internal @call(%arg0: !llvm.ptr, %arg1: i64) -> i64 {
    llvm.return %arg1 : i64
  }
  llvm.mlir.global internal constant @vt() {addr_space = 0 : i32, alignment = 8 : i64} : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)> {
    %0 = llvm.mlir.undef : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    %1 = llvm.mlir.constant(dense<0> : tensor<24xi8>) : !llvm.array<24 x i8>
    %2 = llvm.insertvalue %1, %0[0] : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    %3 = llvm.mlir.addressof @call : !llvm.ptr
    %4 = llvm.insertvalue %3, %2[1] : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    %5 = llvm.insertvalue %3, %4[2] : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
    llvm.return %5 : !llvm.struct<packed (!llvm.array<24 x i8>, !llvm.ptr, !llvm.ptr)>
  }
  llvm.func @f(%d: !llvm.ptr, %x: i64) -> i64 {
    %vt = llvm.mlir.addressof @vt : !llvm.ptr
    %slot = llvm.getelementptr %vt[32] : (!llvm.ptr) -> !llvm.ptr, i8
    %fp = llvm.load %slot : !llvm.ptr -> !llvm.ptr
    %r = llvm.call %fp(%d, %x) : !llvm.ptr, (!llvm.ptr, i64) -> i64
    llvm.return %r : i64
  }
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.call @call(") && !got.contains("llvm.call %"), "{got}");
        assert!(!got.contains("llvm.load"), "{got}");
    }

    /// 字面量 "edx" 的 3 字节比较展开后：`i16` 读偏移 0、1 换成常量（小端：'e' 'd' → 0x6465，'d' 'x' → 0x7864）；
    /// `i8` 读高位为 1 的字节按有符号写；越界的、volatile 的、不是常量全局量的不动
    #[test]
    fn const_load_folded() {
        let src = r#"module {
  llvm.mlir.global internal constant @lit(dense<[101, 100, 120, 200]> : tensor<4xi8>) : !llvm.array<4 x i8>
  llvm.mlir.global internal @var(dense<[1, 2, 3, 4]> : tensor<4xi8>) : !llvm.array<4 x i8>
  llvm.mlir.global internal constant @wide(dense<[258, 772]> : tensor<2xi16>) : !llvm.array<2 x i16>
  llvm.func @f() -> i16 {
    %t = llvm.mlir.addressof @lit : !llvm.ptr
    %a = llvm.load %t : !llvm.ptr -> i16
    %p = llvm.getelementptr inbounds %t[1] : (!llvm.ptr) -> !llvm.ptr, i8
    %b = llvm.load %p : !llvm.ptr -> i16
    %r = llvm.xor %a, %b : i16
    llvm.return %r : i16
  }
  llvm.func @g() -> i8 {
    %t = llvm.mlir.addressof @lit : !llvm.ptr
    %p = llvm.getelementptr inbounds %t[3] : (!llvm.ptr) -> !llvm.ptr, i8
    %b = llvm.load %p : !llvm.ptr -> i8
    llvm.return %b : i8
  }
  llvm.func @h() -> i32 {
    %t = llvm.mlir.addressof @wide : !llvm.ptr
    %b = llvm.load %t : !llvm.ptr -> i32
    llvm.return %b : i32
  }
  llvm.func @kept() -> i32 {
    %t = llvm.mlir.addressof @lit : !llvm.ptr
    %p = llvm.getelementptr inbounds %t[1] : (!llvm.ptr) -> !llvm.ptr, i8
    %b = llvm.load %p : !llvm.ptr -> i32
    %v = llvm.mlir.addressof @var : !llvm.ptr
    %c = llvm.load %v : !llvm.ptr -> i32
    %d = llvm.load volatile %t : !llvm.ptr -> i32
    %e = llvm.add %b, %c : i32
    %r = llvm.add %e, %d : i32
    llvm.return %r : i32
  }
}
"#;
        let got = run(src);
        let body = |f: &str| got.split("llvm.func ").find(|x| x.starts_with(f)).map(String::from).unwrap_or_default();
        let f = body("@f");
        assert!(!f.contains("llvm.load") && f.contains("constant(25701 : i16)") && f.contains("constant(30820 : i16)"), "{got}");
        let g = body("@g");
        assert!(!g.contains("llvm.load") && g.contains("constant(-56 : i8)"), "{got}");
        // 两项 i16（0x0102、0x0304）读成一个 i32：0x03040102
        let h = body("@h");
        assert!(!h.contains("llvm.load") && h.contains("constant(50594050 : i32)"), "{got}");
        assert_eq!(body("@kept").matches("llvm.load").count(), 3, "{got}");
    }

    /// inflate 的 `code_size[HUFFLEN_ORDER[i] as usize]`：表里每一项都 < 19，越界检查折成真；表里有一项不满足的不折
    #[test]
    fn table_compare_folded() {
        let src = r#"module {
  llvm.mlir.global internal constant @order(dense<[16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15]> : tensor<19xi8>) : !llvm.array<19 x i8>
  llvm.func @f(%i: i64) -> i1 {
    %c19 = llvm.mlir.constant(19 : i64) : i64
    %t = llvm.mlir.addressof @order : !llvm.ptr
    %p = llvm.getelementptr inbounds %t[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %x = llvm.load %p : !llvm.ptr -> i8
    %z = llvm.zext %x : i8 to i64
    %ok = llvm.icmp "ult" %z, %c19 : i64
    llvm.return %ok : i1
  }
  llvm.func @g(%i: i64) -> i1 {
    %c18 = llvm.mlir.constant(18 : i64) : i64
    %t = llvm.mlir.addressof @order : !llvm.ptr
    %p = llvm.getelementptr inbounds %t[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
    %x = llvm.load %p : !llvm.ptr -> i8
    %z = llvm.zext %x : i8 to i64
    %ok = llvm.icmp "ult" %z, %c18 : i64
    llvm.return %ok : i1
  }
}
"#;
        let got = run(src);
        let (f, g) = got.split_at(got.find("llvm.func @g").expect("两个函数"));
        assert!(!f.contains("llvm.icmp") && f.contains("llvm.mlir.constant(true)"), "{got}");
        assert!(g.contains("llvm.icmp"), "表里有 18，不折：{got}");
    }
}
