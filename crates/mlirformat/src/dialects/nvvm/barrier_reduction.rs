use super::*;

/// CTA Barrier Reduction Op
#[mlir::op(
    "nvvm.barrier.reduction",
    format = "qualified($reductionOp) $reductionPredicate (`id` `=` $barrierId^)? `->` type($res) attr-dict",
    traits(BoolAttr(aligned), I32(barrier_id, reduction_predicate, res))
)]
pub struct BarrierReductionOp {
    #[name = "barrierId"]
    #[dtype(is = i32)]
    pub barrier_id: Option<ValueId>,
    #[name = "reductionOp"]
    #[attr(dialect = "nvvm.reduction")]
    pub reduction_op: Attribute<'static>,
    #[name = "reductionPredicate"]
    #[dtype(is = i32)]
    pub reduction_predicate: ValueId,
    #[attr(default = "true")]
    pub aligned: Option<Attribute<'static>>,
    pub res: Type<'static>,
}
