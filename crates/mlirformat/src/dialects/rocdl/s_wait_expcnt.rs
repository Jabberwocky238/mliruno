use super::*;

use mlircontext::Attr;

/// Wait until EXPCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.expcnt",
    format = "$count attr-dict",
    traits(I16Attr(count))
)]
pub struct WaitExpcntOp {
    #[attr(int = "i16")]
    pub count: Attr,
}
