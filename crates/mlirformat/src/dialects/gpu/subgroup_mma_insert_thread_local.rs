use super::*;

#[mlir::op(
    "gpu.subgroup_mma_insert_thread_local",
    format = "$value`,` $matrix`[`$indices`]` attr-dict `:` type($value)`,` type($matrix) `->` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SubgroupMmaInsertThreadLocalOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[dtype(el = matrix_ty)]
    pub value_ty: Type<'static>,
    pub matrix_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub res: Type<'static>,
}
