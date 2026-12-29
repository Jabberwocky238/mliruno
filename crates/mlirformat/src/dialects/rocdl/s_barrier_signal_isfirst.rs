use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.s.barrier.signal.isfirst",
    format = "`id` `=` $id attr-dict `->` type($res)",
    traits(I1(res), I32Attr(id))
)]
pub struct BarrierSignalIsfirstOp {
    #[attr(int = "i32")]
    pub id: Attr,
    pub res: Ty,
}
