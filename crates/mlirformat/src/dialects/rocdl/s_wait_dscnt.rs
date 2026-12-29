use super::*;

use mlircontext::Attr;

/// Wait until DSCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.dscnt",
    format = "$count attr-dict",
    traits(I16Attr(count))
)]
pub struct WaitDscntOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
