//! llvm 方言的折叠与常量物化（MLIR `LLVMDialect.cpp`）。
//!
//! `llvm.mlir.constant` 的值就是它的 `value`（`ConstantOp::fold`），canonicalize 因此能把它当常量合并、提到入口块。
//! 常量物化同 `LLVMDialect::materializeConstant`：整数、浮点、元素常量建 `llvm.mlir.constant`。
//! `llvm.extractvalue` 沿 `insertvalue` 链取值（`ExtractValueOp::fold`）：位置相同得插入的值，一方是另一方的前缀
//! 就停，不相交的接着往链上找（上游此时会就地把容器换成链上更早的值，这里不改）。
//! `llvm.mlir.poison` / `undef` 的值是 `#llvm.poison` / `#llvm.undef`，物化回同样的 op（`materializeConstant`）。
//! `llvm.bitcast` 同类型得原值、来回转换得原值（`foldChainableCast`）。

use mlircontext::AttrTrait;
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, TypeData, OpId, Ty, ValueId, Context, TypeTrait};
use mlirformat::{Const, Scalar, Shaped};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::llvm::{self, ICmpPredicate};

use super::arith::{binary, bool_scalar, filled, int_at, konst, unary};
use super::{Fold, Folded, Materialize};

impl<'a> Fold<'a> for llvm::ConstantOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![Folded::Attr(self.value.clone())])
    }
}

/// 常量容器里第 `i` 个元素（MLIR `extractElementAt`）：一维元素常量、数组属性；`#llvm.zero` / `undef` / `poison` 取出来还是自己
fn element_at(ctx: &Context, a: Attr, i: usize) -> Option<Attr> {
    if let Some(k) = Const::elements(ctx, a) {
        if Shaped::dims_of(k.ty, ctx)?.len() != 1 || i >= ctx.element_count(k.ty)? {
            return None;
        }
        let elem = ctx.elem(k.ty).clone();
        return Some(k.at(i).into_attr(ctx, elem));
    }
    match ctx.attr_data(a) {
        AttrData::Array(xs) => xs.get(i).map(|x| x.clone()),
        _ if is_marker(ctx, a, "llvm.zero") || is_marker(ctx, a, "llvm.undef") || is_marker(ctx, a, "llvm.poison") => Some(a.clone()),
        _ => None,
    }
}

/// 位置属性（`array<i64: ..>`）
fn positions(ctx: &Context, pos: &[i64]) -> Attr {
    ctx.dense_array(64, &pos[..])
}

/// 沿 `insertvalue` 链找 `extractvalue` 的来源（MLIR `ExtractValueOp::fold` 的第三段）：
/// 正好插在这个位置得插入的值；插入位置是取的位置的前缀就进到插入的值里接着找；取的位置是插入位置的前缀就停；
/// 不相交就沿容器往前。返回 `Ok(值)` 或停下时的（容器, 剩下的位置）
fn trace(ssa: &StaticSingleAssignment<'_>, mut c: ValueId, want: &[i64]) -> Option<Result<ValueId, (ValueId, Vec<i64>)>> {
    let ctx = ssa.ctx();
    let mut want = want.to_vec();
    while let Some(ins) = ssa.value(c).defining::<llvm::InsertValueOp>() {
        let at = Const::ints_of(ctx, ins.position)?;
        if at == want {
            return Some(Ok(ins.value));
        }
        if want.len() > at.len() && want[..at.len()] == at[..] {
            c = ins.value;
            want.drain(..at.len());
            continue;
        }
        if at.len() > want.len() && at[..want.len()] == want[..] {
            break;
        }
        c = ins.container;
    }
    Some(Err((c, want)))
}

impl<'a> Fold<'a> for llvm::ExtractValueOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if ssa.value(self.container).defining::<llvm::ExtractValueOp>().is_some() {
            return None;
        }
        let want = Const::ints_of(ctx, self.position)?;
        if let Some(Some(mut a)) = consts.first().map(|c| c.map(|a| a.clone())) {
            for &p in &want {
                a = element_at(ctx, a, usize::try_from(p).ok()?)?;
            }
            return Some(alloc::vec![Folded::Attr(a)]);
        }
        match trace(ssa, self.container, &want)? {
            Ok(v) => Some(alloc::vec![Folded::Value(v)]),
            Err(_) => None,
        }
    }

    /// 取自另一个 `extractvalue` 时并成一个；沿 `insertvalue` 链能跳过一段时改取更早的容器
    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let ctx = ssa.ctx();
        let want = Const::ints_of(ctx, self.position)?;
        if let Some(prev) = ssa.value(self.container).defining::<llvm::ExtractValueOp>() {
            let mut pos = Const::ints_of(ctx, prev.position)?;
            pos.extend(want);
            return Some(Self { container: prev.container, position: positions(ctx, &pos), ..self.clone() });
        }
        let Err((c, rest)) = trace(ssa, self.container, &want)? else { return None };
        (c != self.container).then(|| Self { container: c, position: positions(ctx, &rest), ..self.clone() })
    }
}

/// MLIR `foldChainableCast`：同类型的转换得原值；`cast(cast(x : T0 → T1) → T0)` 得 `x`；
/// `cast(cast(x : T0 → T1) → T2)` 原地改成 `cast(x → T2)`
fn chainable(ssa: &StaticSingleAssignment<'_>, arg: ValueId, res: Ty, prev: Option<ValueId>) -> Option<Vec<Folded>> {
    if ssa.value(arg).ty() == res {
        return Some(alloc::vec![Folded::Value(arg)]);
    }
    let p = prev?;
    (ssa.value(p).ty() == res).then(|| alloc::vec![Folded::Value(p)])
}

impl<'a> Fold<'a> for llvm::BitcastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        chainable(ssa, self.arg, self.res, ssa.value(self.arg).defining::<llvm::BitcastOp>().map(|p| p.arg))
    }

    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let prev = ssa.value(self.arg).defining::<llvm::BitcastOp>()?;
        Some(Self { arg: prev.arg, ..self.clone() })
    }
}

impl<'a> Fold<'a> for llvm::AddrSpaceCastOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        chainable(ssa, self.arg, self.res, ssa.value(self.arg).defining::<llvm::AddrSpaceCastOp>().map(|p| p.arg))
    }

    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let prev = ssa.value(self.arg).defining::<llvm::AddrSpaceCastOp>()?;
        Some(Self { arg: prev.arg, ..self.clone() })
    }
}

/// `icmp eq/ne`：两边相同得真 / 假；`alloca` 与空指针比得假 / 真；空指针在左时原地换到右边（MLIR `ICmpOp::fold`）
impl<'a> Fold<'a> for llvm::ICmpOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let eq = match self.predicate {
            ICmpPredicate::Eq => true,
            ICmpPredicate::Ne => false,
            _ => return None,
        };
        if self.lhs == self.rhs {
            return filled(ctx, bool_scalar(eq), self.res);
        }
        let alloca = ssa.value(self.lhs).defining::<llvm::AllocaOp>().is_some();
        (alloca && ssa.value(self.rhs).defining::<llvm::ZeroOp>().is_some()).then(|| filled(ctx, bool_scalar(!eq), self.res))?
    }

    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Self> {
        let swap = matches!(self.predicate, ICmpPredicate::Eq | ICmpPredicate::Ne)
            && ssa.value(self.lhs).defining::<llvm::ZeroOp>().is_some()
            && ssa.value(self.rhs).defining::<llvm::AllocaOp>().is_some();
        swap.then(|| Self { lhs: self.rhs, rhs: self.lhs, ..self.clone() })
    }
}

/// 一个常量 0 下标、类型不变的 `getelementptr` 得基址；常量的动态下标原地挪进 `rawConstantIndices`（MLIR `GEPOp::fold`）
impl<'a> Fold<'a> for llvm::GEPOp {
    /// 有动态下标（可能是常量），或唯一的下标是 0
    fn may_fold(ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        let ctx = ssa.ctx();
        ssa.op(op).operands().len() > 1 || llvm::GEPOp::raw_constant_indices_of(ssa, op).and_then(|r| Const::ints_of(ctx, r)).is_some_and(|r| r[..] == [0])
    }

    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, consts: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let raw = Const::ints_of(ctx, self.raw_constant_indices)?;
        if ssa.value(self.base).ty() != self.res || raw.len() != 1 {
            return None;
        }
        let zero = if raw[0] == GEP_DYNAMIC { konst(ctx, consts, 1)?.scalar_int(ctx)?.is_zero() } else { raw[0] == 0 };
        zero.then(|| alloc::vec![Folded::Value(self.base)])
    }

    fn fold_in_place(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, consts: &[Option<Attr>]) -> Option<Self> {
        let ctx = ssa.ctx();
        let mut raw = Const::ints_of(ctx, self.raw_constant_indices)?;
        let mut dynamic = Vec::new();
        let mut k = 0;
        let mut changed = false;
        for r in &mut raw {
            if *r != GEP_DYNAMIC {
                continue;
            }
            k += 1;
            let c = konst(ctx, consts, k).and_then(|c| c.scalar_int(ctx)).map(|i| i.signed()).filter(|&i| i32::try_from(i).is_ok() && i != i128::from(i32::MIN));
            match c {
                Some(i) => {
                    *r = i as i64;
                    changed = true;
                }
                None => dynamic.push(self.dynamic_indices[k - 1]),
            }
        }
        let values = raw.into();
        changed.then(|| Self { dynamic_indices: dynamic, raw_constant_indices: ctx.attr(AttrData::DenseArray { elem: Ty::I32, values }), ..self.clone() })
    }
}

/// `rawConstantIndices` 里表示动态下标的值
const GEP_DYNAMIC: i64 = i32::MIN as i64;

/// 单元素向量取第 0 个得第一个源（MLIR `ShuffleVectorOp::fold`）
impl<'a> Fold<'a> for llvm::ShuffleVectorOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let one = Shaped::vector(ssa.value(self.v1).ty(), ctx).is_some_and(|v| v.shape.is_some_and(|d| d == [Dim::Static(1)]));
        (one && Const::ints_of(ctx, self.mask)? == [0]).then(|| alloc::vec![Folded::Value(self.v1)])
    }
}

impl<'a> Fold<'a> for llvm::ZExtOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let w = Shaped::int_width_of(ctx.elem(self.res), ctx).map(|w| w.0)?;
        unary(ctx, c, self.res, |s| Some(Scalar::Int(s.int()?.zext(w))))
    }
}

/// 移位量在位宽内时常量折叠（超出的上游留作 poison 待办，这里也不折）
impl<'a> Fold<'a> for llvm::ShlOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        binary(ctx, c, self.res, |a, b| {
            let (a, b) = (a.int()?, b.int()?);
            (b.unsigned() < u128::from(a.width)).then(|| Scalar::Int(a.shl(b.unsigned() as u32)))
        })
    }
}

/// `x | 0` 是 `x`（JS 的 `x | 0`）；两边都是常量时折叠
impl<'a> Fold<'a> for llvm::OrOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, c: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        for (i, x) in [(1, self.lhs), (0, self.rhs)] {
            if int_at(ctx, c, i).is_some_and(mlirformat::ApInt::is_zero) {
                return Some(alloc::vec![Folded::Value(x)]);
            }
        }
        binary(ctx, c, self.res, |a, b| Some(Scalar::Int(a.int()?.or(b.int()?))))
    }
}

/// `llvm.mlir.addressof @g` 的值是符号 `@g`（`AddressOfOp::fold`），物化回 `addressof`
impl<'a> Fold<'a> for llvm::AddressOfOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![Folded::Attr(self.global_name.clone())])
    }
}

impl<'a> Materialize<'a> for llvm::AddressOfOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        let ty = h;
        (matches!(ctx.attr_data(value), AttrData::SymbolRef(_)) && is_ptr(ctx, ty)).then(|| Self { global_name: value.clone(), res: h, ..Default::default() })
    }
}

/// `llvm.dso_local_equivalent @f` 的值是 `#llvm.dso_local_equivalent<@f>`（`DSOLocalEquivalentOp::fold`）
impl<'a> Fold<'a> for llvm::DSOLocalEquivalentOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        let ext = ctx.attr(AttrData::Extended { name: ctx.sym("llvm.dso_local_equivalent"), params: alloc::boxed::Box::from([self.function_name]), ty: None });
        Some(alloc::vec![Folded::Attr(ext)])
    }
}

impl<'a> Materialize<'a> for llvm::DSOLocalEquivalentOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        let AttrData::Extended { name, params, .. } = ctx.attr_data(value) else { return None };
        let [f] = params[..] else { return None };
        (ctx.sym_str(*name) == "llvm.dso_local_equivalent").then(|| Self { function_name: f, res: ty, ..Default::default() })
    }
}

/// `llvm.mlir.metadata_as_value` 的值是它包的元数据（`MetadataAsValueOp::fold`），物化回自己（结果是 `!llvm.metadata`）
impl<'a> Fold<'a> for llvm::MetadataAsValueOp {
    fn fold(&self, _: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        Some(alloc::vec![Folded::Attr(self.metadata.clone())])
    }
}

impl<'a> Materialize<'a> for llvm::MetadataAsValueOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, h: Ty) -> Option<Self> {
        let ty = h;
        let md = llvm::LlvmMetadata::of(ty, ssa.ctx()).is_some();
        md.then(|| Self { metadata: value.clone(), res: h, ..Default::default() })
    }
}

/// `llvm.mlir.zero`：整数 / 浮点得内建的 0，其余得 `#llvm.zero`（`ZeroOp::fold`），后者物化回 `llvm.mlir.zero`
impl<'a> Fold<'a> for llvm::ZeroOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        if matches!(ctx.ty_data(self.res), TypeData::Integer { .. } | TypeData::Float(_)) {
            let z = Scalar::zero(ctx, self.res)?;
            return Some(alloc::vec![Folded::Attr(z.into_attr(ctx, self.res.clone()))]);
        }
        Some(alloc::vec![Folded::Attr(llvm::ZeroAttr.attr(ctx))])
    }
}

impl<'a> Materialize<'a> for llvm::ZeroOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        is_marker(ctx, value, "llvm.zero").then(|| Self { res: ty, ..Default::default() })
    }
}

/// `!llvm.ptr`（任意地址空间）
fn is_ptr(ctx: &Context, ty: Ty) -> bool {
    llvm::LlvmPtr::of(ty, ctx).is_some()
}

/// `#llvm.poison` / `#llvm.undef`（MLIR `LLVM::PoisonAttr` / `UndefAttr`，与 `#ub.poison` 不同）
fn marker(ctx: &Context, name: &str) -> Attr {
    crate::consts::raw_attr(ctx, name, "")
}

fn is_marker(ctx: &Context, a: Attr, name: &str) -> bool {
    matches!(ctx.attr_data(a), AttrData::Extended { name: n, params, ty: None } if params.is_empty() && ctx.sym_str(*n) == name)
}

/// `llvm.mlir.poison` 的值是 `#llvm.poison`（`PoisonOp::fold`），因此算常量，canonicalize 合并、上提它
impl<'a> Fold<'a> for llvm::PoisonOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        Some(alloc::vec![Folded::Attr(marker(ctx, "llvm.poison"))])
    }
}

/// `llvm.mlir.undef` 的值是 `#llvm.undef`（`UndefOp::fold`）
impl<'a> Fold<'a> for llvm::UndefOp {
    fn fold(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, _: &[Option<Attr>]) -> Option<Vec<Folded>> {
        let ctx = ssa.ctx();
        Some(alloc::vec![Folded::Attr(marker(ctx, "llvm.undef"))])
    }
}

impl<'a> Materialize<'a> for llvm::PoisonOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        is_marker(ctx, value, "llvm.poison").then(|| Self { res: ty, ..Default::default() })
    }
}

impl<'a> Materialize<'a> for llvm::UndefOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        is_marker(ctx, value, "llvm.undef").then(|| Self { res: ty, ..Default::default() })
    }
}

impl<'a> Materialize<'a> for llvm::ConstantOp {
    fn materialize(ssa: &StaticSingleAssignment<'_>, value: Attr, ty: Ty) -> Option<Self> {
        let ctx = ssa.ctx();
        if !matches!(ctx.attr_data(value), AttrData::Bool(_) | AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Float { .. } | AttrData::Builtin { .. }) {
            return None;
        }
        Some(Self {
            value: value.clone(),
            res: ty,
            ..Default::default()
        })
    }
}
