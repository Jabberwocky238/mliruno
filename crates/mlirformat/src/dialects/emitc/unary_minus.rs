use super::*;

/// Unary minus operation
#[mlir::op(
    "emitc.unary_minus",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct UnaryMinusOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}
