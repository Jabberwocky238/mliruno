use super::*;

/// Function return operation
#[mlir::op(
    "emitc.return",
    format = "attr-dict ($operand^ `:` type($operand))?",
    traits(Pure, IsTerminator, ReturnLike)
)]
pub struct ReturnOp {
    pub operand: Option<ValueId>,
}
