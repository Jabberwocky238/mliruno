use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.s.barrier.signal",
    format = "`id` `=` $id attr-dict",
    traits(I32Attr(id))
)]
pub struct BarrierSignalOp {
    #[attr(int = "i32")]
    pub id: Attr,
}
