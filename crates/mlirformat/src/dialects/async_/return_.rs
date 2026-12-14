use super::*;

/// Async function return operation
#[mlir::op(
    "async.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, HasParent(FuncOp), AsyncReturn(operands))
)]
pub struct ReturnOp {
    pub operands: Vec<ValueId>,
}
