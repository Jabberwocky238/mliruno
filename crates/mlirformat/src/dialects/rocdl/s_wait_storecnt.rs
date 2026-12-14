use super::*;

/// Wait until STORECNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.storecnt",
    format = "$count attr-dict",
    traits(CountI16(count))
)]
pub struct WaitStorecntOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
