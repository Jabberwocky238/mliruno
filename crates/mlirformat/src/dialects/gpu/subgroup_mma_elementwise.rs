use super::*;

#[mlir::op(
    "gpu.subgroup_mma_elementwise",
    format = "$opType $args attr-dict `:` functional-type($args, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AnyTypeOf<GPU_MMAMatrix>(args, res))
)]
pub struct SubgroupMmaElementwiseOp {
    pub args: Vec<ValueId>,
    #[name = "opType"]
    #[attr(dialect = "gpu<mma_element_wise")]
    pub op_type: Attribute<'static>,
    pub res: Type<'static>,
}
