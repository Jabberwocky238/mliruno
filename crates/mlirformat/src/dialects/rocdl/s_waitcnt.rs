use super::*;

#[mlir::op(
    "rocdl.s.waitcnt",
    format = "attr-dict $bitfield"
)]
pub struct SWaitcntOp {
    #[attr(int = "i32")]
    pub bitfield: Attribute<'static>,
}
