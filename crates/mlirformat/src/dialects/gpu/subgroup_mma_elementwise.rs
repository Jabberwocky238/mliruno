use super::*;

#[mlir::op(
    "gpu.subgroup_mma_elementwise",
    format = "$opType $args attr-dict `:` functional-type($args, $res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SubgroupMmaElementwiseOp {
    pub args: Vec<ValueId>,
    #[attr(name = "opType", dialect = "gpu<mma_element_wise")]
    pub op_type: Attribute<'static>,
    pub res: Type<'static>,
}
