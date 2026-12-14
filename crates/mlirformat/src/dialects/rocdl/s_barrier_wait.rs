use super::*;

#[mlir::op(
    "rocdl.s.barrier.wait",
    format = "`id` `=` $id attr-dict",
    traits(IdI16(id))
)]
pub struct BarrierWaitOp {
    #[attr(int = "i16")]
    pub id: Attribute<'static>,
}
