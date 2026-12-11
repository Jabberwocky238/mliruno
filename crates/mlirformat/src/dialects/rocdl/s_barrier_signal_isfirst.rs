use super::*;

#[mlir::op(
    "rocdl.s.barrier.signal.isfirst",
    format = "`id` `=` $id attr-dict `->` type($res)"
)]
pub struct BarrierSignalIsfirstOp {
    #[attr(int = "i32")]
    pub id: Attribute<'static>,
    pub res: Type<'static>,
}
