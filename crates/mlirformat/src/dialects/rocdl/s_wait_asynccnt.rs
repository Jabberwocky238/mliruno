use super::*;

/// Wait until ASYNCCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.asynccnt",
    format = "$count attr-dict",
    traits(CountI16(count))
)]
pub struct WaitAsynccntOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
