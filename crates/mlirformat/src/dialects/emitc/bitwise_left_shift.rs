use super::*;

/// Bitwise left shift operation
#[mlir::op(
    "emitc.bitwise_left_shift",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct BitwiseLeftShiftOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
