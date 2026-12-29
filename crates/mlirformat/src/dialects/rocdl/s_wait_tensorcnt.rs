use super::*;

use mlircontext::Attr;

/// Wait until TENSORCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.tensorcnt",
    format = "$count attr-dict",
    traits(I16Attr(count))
)]
pub struct WaitTensorcntOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
