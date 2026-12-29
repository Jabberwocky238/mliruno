use super::*;

#[mlir::op(
    "scf.reduce",
    format = "(`(` $operands^ `:` type($operands) `)`)? $reductions attr-dict",
    traits(HasRecursiveMemoryEffects, IsTerminator),
    verify(HasParent(ParallelOp), Reductions(operands, reductions))
)]
pub struct ReduceOp {
    pub operands: Vec<ValueId>,
    pub reductions: Vec<RegionId>,
}
