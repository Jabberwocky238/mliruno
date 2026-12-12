use super::*;

/// Bitwise not operation
#[mlir::op(
    "emitc.bitwise_not",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct BitwiseNotOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}
