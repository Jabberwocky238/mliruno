use super::*;

#[mlir::op(
    "gpu.subgroup_mma_constant_matrix",
    format = "$value attr-dict `:` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SubgroupMmaConstantMatrixOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(el = res)]
    pub value_ty: Type<'static>,
    pub res: Type<'static>,
}
