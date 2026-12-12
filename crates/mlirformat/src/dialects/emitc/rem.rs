use super::*;

/// Remainder operation
#[mlir::op(
    "emitc.rem",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct RemOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
