use super::*;

use mlircontext::Attr;

/// Wait until ASYNCCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.asynccnt",
    format = "$count attr-dict",
    traits(I16Attr(count))
)]
pub struct WaitAsynccntOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
