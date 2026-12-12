use super::*;

/// Addition operation
#[mlir::op(
    "emitc.add",
    format = "operands attr-dict `:` functional-type(operands, results)"
)]
pub struct AddOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub result: Type<'static>,
}
