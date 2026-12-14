use super::*;

/// Wait until DSCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.dscnt",
    format = "$count attr-dict",
    traits(CountI16(count))
)]
pub struct WaitDscntOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
