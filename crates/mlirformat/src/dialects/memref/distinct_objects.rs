use super::*;

#[mlir::op(
    "memref.distinct_objects",
    format = "$operands attr-dict `:` type($operands)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, DistinctObjectsTrait, NoMemoryEffect)
)]
pub struct DistinctObjectsOp {
    pub operands: Vec<ValueId>,
    #[dtype(eq = operands)]
    pub results: Vec<Type<'static>>,
}
