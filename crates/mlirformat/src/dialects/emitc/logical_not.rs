use super::*;

/// Logical not operation
#[mlir::op(
    "emitc.logical_not",
    format = "operands attr-dict `:` type(operands)"
)]
pub struct LogicalNotOp {
    pub operand: ValueId,
    pub result: Type<'static>,
}
