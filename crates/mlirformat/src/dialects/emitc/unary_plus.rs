use super::*;

/// Unary plus operation
#[mlir::op(
    "emitc.unary_plus",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct UnaryPlusOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}
