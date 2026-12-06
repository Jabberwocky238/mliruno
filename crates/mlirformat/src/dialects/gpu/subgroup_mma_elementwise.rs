use super::*;

#[mlir::op(
    "gpu.subgroup_mma_elementwise",
    format = "$opType $args attr-dict `:` functional-type($args, $res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SubgroupMmaElementwiseOp {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(name = "opType", dialect = "gpu<mma_element_wise")]
    pub op_type: Attribute<'static>,
    pub args_ty: Vec<Type<'static>>,
    pub res: Type<'static>,
}
