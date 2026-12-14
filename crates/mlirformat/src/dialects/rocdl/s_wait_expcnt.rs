use super::*;

/// Wait until EXPCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.expcnt",
    format = "$count attr-dict",
    traits(CountI16(count))
)]
pub struct WaitExpcntOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
