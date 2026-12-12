use super::*;

/// Bitwise or operation
#[mlir::op(
    "emitc.bitwise_or",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct BitwiseOrOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
