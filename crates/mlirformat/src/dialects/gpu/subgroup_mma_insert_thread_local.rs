use super::*;

#[mlir::op(
    "gpu.subgroup_mma_insert_thread_local",
    format = "$value`,` $matrix`[`$indices`]` attr-dict `:` type($value)`,` type($matrix) `->` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<AnyIntegerOrFloat>(value), AnyTypeOf<GPU_MMAMatrix>(matrix, res), Index(indices))
)]
pub struct SubgroupMmaInsertThreadLocalOp {
    #[dtype(el = matrix)]
    pub value: ValueId,
    pub matrix: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub res: Type<'static>,
}
