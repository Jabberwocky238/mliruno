use super::*;

#[mlir::op(
    "rocdl.s.get.barrier.state",
    format = "`id` `=` $id attr-dict `->` type($res)"
)]
pub struct GetBarrierStateOp {
    #[attr(int = "i32")]
    pub id: Attribute<'static>,
    pub res: Type<'static>,
}
