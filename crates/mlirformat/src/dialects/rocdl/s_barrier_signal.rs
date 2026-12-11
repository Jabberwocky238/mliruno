use super::*;

#[mlir::op(
    "rocdl.s.barrier.signal",
    format = "`id` `=` $id attr-dict"
)]
pub struct BarrierSignalOp {
    #[attr(int = "i32")]
    pub id: Attribute<'static>,
}
