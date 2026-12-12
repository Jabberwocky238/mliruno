use super::*;

/// Logical or operation
#[mlir::op(
    "emitc.logical_or",
    format = "operands attr-dict `:` type(operands)"
)]
pub struct LogicalOrOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
