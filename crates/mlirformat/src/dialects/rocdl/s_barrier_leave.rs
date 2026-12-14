use super::*;

#[mlir::op(
    "rocdl.s.barrier.leave",
    format = "`id` `=` $id attr-dict",
    traits(I16Attr(id))
)]
pub struct BarrierLeaveOp {
    #[attr(int = "i16")]
    pub id: Attribute<'static>,
}
