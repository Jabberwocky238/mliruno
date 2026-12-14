use super::*;

/// Shape function return operation
#[mlir::op(
    "shape.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, HasParent(FuncOp))
)]
pub struct ReturnOp {
    pub operands: Vec<ValueId>,
}
