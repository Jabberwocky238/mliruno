use super::*;

/// CTA Barrier Synchronization Op
#[mlir::op(
    "nvvm.barrier",
    format = "(`id` `=` $barrierId^)? (`number_of_threads` `=` $numberOfThreads^)? attr-dict",
    traits(BoolAttr(aligned), I32(barrier_id, number_of_threads), AttrSizedOperandSegments)
)]
pub struct BarrierOp {
    #[name = "barrierId"]
    #[dtype(is = i32)]
    pub barrier_id: Option<ValueId>,
    #[name = "numberOfThreads"]
    #[dtype(is = i32)]
    pub number_of_threads: Option<ValueId>,
    #[attr(default = "true")]
    pub aligned: Option<Attribute<'static>>,
}
