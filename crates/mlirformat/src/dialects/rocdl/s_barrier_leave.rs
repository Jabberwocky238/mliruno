use super::*;

#[mlir::op(
    "rocdl.s.barrier.leave",
    format = "`id` `=` $id attr-dict",
    traits(IdI16(id))
)]
pub struct BarrierLeaveOp {
    #[attr(int = "i16")]
    pub id: Attribute<'static>,
}
