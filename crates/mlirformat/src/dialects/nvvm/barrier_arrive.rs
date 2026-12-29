use super::*;

use mlircontext::Attr;

#[mlir::op(
    "nvvm.barrier.arrive",
    format = "(`id` `=` $barrierId^)? `number_of_threads` `=` $numberOfThreads attr-dict",
    traits(BoolAttr(aligned), I32(barrier_id, number_of_threads))
)]
pub struct BarrierArriveOp {
    #[name = "barrierId"]
    #[dtype(is = i32)]
    pub barrier_id: Option<ValueId>,
    #[name = "numberOfThreads"]
    #[dtype(is = i32)]
    pub number_of_threads: ValueId,
    #[attr(default = "true")]
    pub aligned: Option<Attr>,
}
