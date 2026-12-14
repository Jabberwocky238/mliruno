use super::*;

#[mlir::op(
    "gpu.subgroup_mma_constant_matrix",
    format = "$value attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<GPU_MMAMatrix>(res))
)]
pub struct SubgroupMmaConstantMatrixOp {
    #[dtype(el = res)]
    pub value: ValueId,
    pub res: Type<'static>,
}
