use super::*;

/// `ml_program.output %a, %b : t, u`：结束 `subgraph`
#[mlir::op(
    "ml_program.output",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(Pure, IsTerminator, ReturnLike, AnyType(operands)),
    verify(HasParent(SubgraphOp), OutputMatchesSubgraph(operands))
)]
pub struct OutputOp {
    pub operands: Vec<ValueId>,
}
