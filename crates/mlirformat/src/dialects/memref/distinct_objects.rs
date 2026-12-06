use super::*;

#[mlir::op(
    "memref.distinct_objects",
    format = "$operands attr-dict `:` type($operands)",
    results(results),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, DistinctObjectsTrait)
)]
pub struct DistinctObjectsOp {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'static>>,
    #[dtype(eq = operands_ty)]
    pub results: Vec<Type<'static>>,
}
