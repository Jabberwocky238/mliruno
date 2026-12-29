use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.s.waitcnt",
    format = "attr-dict $bitfield",
    traits(I32Attr(bitfield))
)]
pub struct SWaitcntOp {
    #[attr(int = "i32")]
    pub bitfield: Attr,
}
