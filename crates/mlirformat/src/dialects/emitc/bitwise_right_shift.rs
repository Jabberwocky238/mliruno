use super::*;

/// Bitwise right shift operation
#[mlir::op(
    "emitc.bitwise_right_shift",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct BitwiseRightShiftOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
