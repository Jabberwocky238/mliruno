use super::*;

/// Logical and operation
#[mlir::op(
    "emitc.logical_and",
    format = "operands attr-dict `:` type(operands)"
)]
pub struct LogicalAndOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
