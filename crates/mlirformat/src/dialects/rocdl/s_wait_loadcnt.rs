use super::*;

use mlircontext::Attr;

/// Wait until LOADCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.loadcnt",
    format = "$count attr-dict",
    traits(I16Attr(count))
)]
pub struct WaitLoadcntOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
