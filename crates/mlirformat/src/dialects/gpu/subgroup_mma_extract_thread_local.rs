use super::*;

#[mlir::op(
    "gpu.subgroup_mma_extract_thread_local",
    format = "$matrix`[`$indices`]` attr-dict `:` type($matrix) `->` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SubgroupMmaExtractThreadLocalOp {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub matrix_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    #[dtype(el = matrix_ty)]
    pub res: Type<'static>,
}
