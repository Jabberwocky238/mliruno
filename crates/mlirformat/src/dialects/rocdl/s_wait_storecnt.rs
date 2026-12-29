use super::*;

use mlircontext::Attr;

/// Wait until STORECNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.storecnt",
    format = "$count attr-dict",
    traits(I16Attr(count))
)]
pub struct WaitStorecntOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
