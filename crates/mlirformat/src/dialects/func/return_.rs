use super::*;

#[mlir::op(
    "func.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(operands)),
    verify(HasParent(FuncOp), ReturnMatchesFunc(operands))
)]
pub struct Return {
    pub operands: Vec<ValueId>,
}
