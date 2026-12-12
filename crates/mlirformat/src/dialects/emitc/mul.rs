use super::*;

/// Multiplication operation
#[mlir::op(
    "emitc.mul",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct MulOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
