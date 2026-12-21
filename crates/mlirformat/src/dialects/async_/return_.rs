use super::*;

/// Async function return operation
#[mlir::op(
    "async.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike, HasParent(FuncOp), AsyncReturn(operands))
)]
pub struct ReturnOp {
    pub operands: Vec<ValueId>,
}
