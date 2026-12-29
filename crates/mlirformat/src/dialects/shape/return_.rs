use super::*;

/// Shape function return operation
#[mlir::op(
    "shape.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike),
    verify(HasParent(FuncOp))
)]
pub struct ReturnOp {
    pub operands: Vec<ValueId>,
}
