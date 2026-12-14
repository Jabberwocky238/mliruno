use super::*;

#[mlir::op(
    "rocdl.s.barrier.signal",
    format = "`id` `=` $id attr-dict",
    traits(IdI32(id))
)]
pub struct BarrierSignalOp {
    #[attr(int = "i32")]
    pub id: Attribute<'static>,
}
