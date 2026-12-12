use super::*;

/// Division operation
#[mlir::op(
    "emitc.div",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct DivOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
