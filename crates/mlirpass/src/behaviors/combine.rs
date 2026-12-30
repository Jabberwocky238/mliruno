//! 行为"组合运算"：可归约的二元组合运算（`arith.addf`、`arith.maxsi` ..，MLIR 的 `arith::AtomicRMWKind` 里除 `assign` 外的那些）
//! 共有的性质——种类、单位元（MLIR `arith::getIdentityValueAttr`）、归约名。
//!
//! 按 trait 生效：组合运算的 op 结构体实现 [`Combine`]（给出种类），用 [`OpRow::combine`] 登记，
//! 外部方言也一样。原子读改写按种类编号认（[`Combiner::of_atomic_rmw`]）。
//! 用到的地方：affine-super-vectorize、lower-affine 的 `affine.parallel` 归约、shard-partition 的 linalg 归约。

use alloc::boxed::Box;

use mlircontext::{Attr, Op, OpId, Ty, TypeData, Context};
use mlirformat::{ApFloat, ApInt, Scalar, Shaped};
use mlirformat::dialects::arith;
use mlircontext::StaticSingleAssignment;

use super::{Behaviors, OpRow, Typed};

/// 行为"组合运算"：按具体 op 结构体实现，给出它是哪种组合运算
pub trait Combine {
    const KIND: Combiner;
}

/// 表里的一项：知道具体类型
pub trait CombineHandler: Send + Sync {
    fn kind(&self) -> Combiner;
}

impl<T: Combine> CombineHandler for Typed<T> {
    fn kind(&self) -> Combiner {
        T::KIND
    }
}

/// "组合运算"一列的视图
#[derive(Clone, Copy)]
pub struct Combines<'b>(&'b Behaviors);

impl Combines<'_> {
    /// `op` 是哪种组合运算；不是（没登记）为 `None`
    pub fn of(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Combiner> {
        Some(self.0.row(ssa, op)?.combine.as_deref()?.kind())
    }
}

impl Behaviors {
    /// "组合运算"一列（可归约的二元运算）
    #[inline]
    pub fn combine(&self) -> Combines<'_> {
        Combines(self)
    }
}

impl<T: Op + 'static> OpRow<'_, T> {
    /// 登记组合运算
    pub fn combine(self) -> Self
    where
        T: Combine,
    {
        self.set(|r| r.combine = Some(Box::new(Typed::<T>::new())))
    }
}

/// 登记上游 arith 的组合运算
pub(super) fn register(b: &mut Behaviors) {
    b.op::<arith::AddF>().combine();
    b.op::<arith::MulF>().combine();
    b.op::<arith::AddI>().combine();
    b.op::<arith::MulI>().combine();
    b.op::<arith::AndI>().combine();
    b.op::<arith::OrI>().combine();
    b.op::<arith::XOrI>().combine();
    b.op::<arith::MinimumF>().combine();
    b.op::<arith::MaximumF>().combine();
    b.op::<arith::MinNumF>().combine();
    b.op::<arith::MaxNumF>().combine();
    b.op::<arith::MinSI>().combine();
    b.op::<arith::MaxSI>().combine();
    b.op::<arith::MinUI>().combine();
    b.op::<arith::MaxUI>().combine();
}

impl Combine for arith::AddF {
    const KIND: Combiner = Combiner::AddF;
}

impl Combine for arith::MulF {
    const KIND: Combiner = Combiner::MulF;
}

impl Combine for arith::AddI {
    const KIND: Combiner = Combiner::AddI;
}

impl Combine for arith::MulI {
    const KIND: Combiner = Combiner::MulI;
}

impl Combine for arith::AndI {
    const KIND: Combiner = Combiner::AndI;
}

impl Combine for arith::OrI {
    const KIND: Combiner = Combiner::OrI;
}

impl Combine for arith::XOrI {
    const KIND: Combiner = Combiner::XOrI;
}

impl Combine for arith::MinimumF {
    const KIND: Combiner = Combiner::MinimumF;
}

impl Combine for arith::MaximumF {
    const KIND: Combiner = Combiner::MaximumF;
}

impl Combine for arith::MinNumF {
    const KIND: Combiner = Combiner::MinNumF;
}

impl Combine for arith::MaxNumF {
    const KIND: Combiner = Combiner::MaxNumF;
}

impl Combine for arith::MinSI {
    const KIND: Combiner = Combiner::MinSI;
}

impl Combine for arith::MaxSI {
    const KIND: Combiner = Combiner::MaxSI;
}

impl Combine for arith::MinUI {
    const KIND: Combiner = Combiner::MinUI;
}

impl Combine for arith::MaxUI {
    const KIND: Combiner = Combiner::MaxUI;
}

/// 组合运算的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combiner {
    AddF,
    MulF,
    AddI,
    MulI,
    AndI,
    OrI,
    XOrI,
    MinimumF,
    MaximumF,
    MinNumF,
    MaxNumF,
    MinSI,
    MaxSI,
    MinUI,
    MaxUI,
}

impl Combiner {
    /// `arith::AtomicRMWKind` 的编号 `k` 对应的组合运算（`assign` 没有）
    pub(crate) fn of_atomic_rmw(k: i64) -> Option<Self> {
        use mlirformat::dialects::memref::AtomicRMWKind as K;
        use mlirformat::Cases;
        Some(match K::from_index(k)? {
            K::addf => Combiner::AddF,
            K::addi => Combiner::AddI,
            K::andi => Combiner::AndI,
            K::maximumf => Combiner::MaximumF,
            K::maxnumf => Combiner::MaxNumF,
            K::maxs => Combiner::MaxSI,
            K::maxu => Combiner::MaxUI,
            K::minimumf => Combiner::MinimumF,
            K::minnumf => Combiner::MinNumF,
            K::mins => Combiner::MinSI,
            K::minu => Combiner::MinUI,
            K::mulf => Combiner::MulF,
            K::muli => Combiner::MulI,
            K::ori => Combiner::OrI,
            K::xori => Combiner::XOrI,
            K::assign => return None,
        })
    }

    /// 单位元做成类型为 `ty` 的标量常量属性；没有时为 `None`
    pub(crate) fn identity_attr(self, ctx: &Context, ty: Ty) -> Option<Attr> {
        Some(self.identity(ctx, ty)?.into_attr(ctx, ty))
    }

    /// `shard` 方言的归约种类助记符（上游 `getReductionKind`；没有对应的为 `generic`）
    pub(crate) fn shard_kind(self) -> mlirformat::dialects::shard::ReductionKind {
        use mlirformat::dialects::shard::ReductionKind as K;
        match self {
            Combiner::AddF | Combiner::AddI => K::sum,
            Combiner::MulF | Combiner::MulI => K::product,
            Combiner::MaximumF | Combiner::MaxUI | Combiner::MaxSI => K::max,
            Combiner::MinimumF | Combiner::MinUI | Combiner::MinSI => K::min,
            Combiner::OrI => K::bitwise_or,
            Combiner::XOrI => K::bitwise_xor,
            Combiner::AndI => K::bitwise_and,
            Combiner::MinNumF | Combiner::MaxNumF => K::generic,
        }
    }

    /// `vector.reduction` 的 `#vector.kind`
    pub(crate) fn vector_kind(self) -> mlirformat::dialects::vector::CombiningKind {
        use mlirformat::dialects::vector::CombiningKind as K;
        match self {
            Combiner::AddF | Combiner::AddI => K::add,
            Combiner::MulF | Combiner::MulI => K::mul,
            Combiner::AndI => K::and,
            Combiner::OrI => K::or,
            Combiner::XOrI => K::xor,
            Combiner::MinimumF => K::minimumf,
            Combiner::MaximumF => K::maximumf,
            Combiner::MinNumF => K::minnumf,
            Combiner::MaxNumF => K::maxnumf,
            Combiner::MinSI => K::minsi,
            Combiner::MaxSI => K::maxsi,
            Combiner::MinUI => K::minui,
            Combiner::MaxUI => K::maxui,
        }
    }

    /// 单位元（MLIR `getIdentityValueAttr`）
    pub(crate) fn identity(self, ctx: &Context, ty: Ty) -> Option<Scalar> {
        if let TypeData::Float(k) = ctx.ty_data(ty) {
            let f = |x: f64| ApFloat::from_f64(*k, x).map(Scalar::Float);
            return match self {
                Combiner::AddF => Scalar::zero(ctx, ty),
                Combiner::MulF => f(1.0),
                Combiner::MaximumF => f(f64::NEG_INFINITY),
                Combiner::MinimumF => f(f64::INFINITY),
                Combiner::MaxNumF => f(-f64::NAN),
                Combiner::MinNumF => f(f64::NAN),
                _ => None,
            };
        }
        let (w, _) = Shaped::int_width_of(ty, ctx)?;
        let i = |v: ApInt| Some(Scalar::Int(v));
        match self {
            Combiner::AddI | Combiner::MaxUI | Combiner::OrI | Combiner::XOrI => i(ApInt::zero(w)),
            Combiner::AndI | Combiner::MinUI => i(ApInt::all_ones(w)),
            Combiner::MaxSI => i(ApInt::signed_min(w)),
            Combiner::MinSI => i(ApInt::signed_max(w)),
            Combiner::MulI => i(ApInt::new(w, 1)),
            _ => None,
        }
    }
}
