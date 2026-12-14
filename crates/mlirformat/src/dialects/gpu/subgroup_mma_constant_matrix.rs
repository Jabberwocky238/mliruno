use super::*;

#[mlir::op(
    "gpu.subgroup_mma_constant_matrix",
    format = "$value attr-dict `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<(SI<8>, UI<8>, I<32>, F<16>, F<32>)>(value), AnyTypeOf<GPU_MMAMatrix>(res))
)]
pub struct SubgroupMmaConstantMatrixOp {
    #[dtype(el = res)]
    pub value: ValueId,
    pub res: Type<'static>,
}
