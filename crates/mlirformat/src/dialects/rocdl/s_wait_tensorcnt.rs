use super::*;

/// Wait until TENSORCNT is less than or equal to `count`
#[mlir::op(
    "rocdl.s.wait.tensorcnt",
    format = "$count attr-dict",
    traits(CountI16(count))
)]
pub struct WaitTensorcntOp {
    #[attr(int = "i16")]
    pub count: Attribute<'static>,
}
