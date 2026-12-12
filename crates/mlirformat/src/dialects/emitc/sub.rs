use super::*;

/// Subtraction operation
#[mlir::op(
    "emitc.sub",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct SubOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
