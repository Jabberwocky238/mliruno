use super::*;

/// `ml_program.output %a, %b : t, u`：结束 `subgraph`
#[mlir::op(
    "ml_program.output",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, NoMemoryEffect, ReturnLike, HasParent(SubgraphOp), AnyType(operands), OutputMatchesSubgraph(operands))
)]
pub struct OutputOp {
    pub operands: Vec<ValueId>,
}
