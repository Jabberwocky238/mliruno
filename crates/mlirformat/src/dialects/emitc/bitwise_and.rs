use super::*;

/// Bitwise and operation
#[mlir::op(
    "emitc.bitwise_and",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct BitwiseAndOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
