use super::*;

#[mlir::op(
    "scf.reduce",
    format = "(`(` $operands^ `:` type($operands) `)`)? $reductions attr-dict",
    traits(HasRecursiveMemoryEffects, IsTerminator)
)]
pub struct ReduceOp {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub reductions: Vec<RegionId>,
    pub operands_ty: Vec<Type<'static>>,
}
