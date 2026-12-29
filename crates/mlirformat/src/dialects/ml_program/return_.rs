use super::*;

/// `ml_program.return %a, %b : t, u`：结束 `func`
#[mlir::op(
    "ml_program.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(operands)),
    verify(HasParent(FuncOp), MlProgramReturnMatchesFunc(operands))
)]
pub struct ReturnOp {
    pub operands: Vec<ValueId>,
}
