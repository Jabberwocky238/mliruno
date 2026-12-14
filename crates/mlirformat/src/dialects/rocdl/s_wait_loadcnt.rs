use super::*;

/// Wait until LOADCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.loadcnt",
    format = "$count attr-dict",
    traits(CountI16(count))
)]
pub struct WaitLoadcntOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
