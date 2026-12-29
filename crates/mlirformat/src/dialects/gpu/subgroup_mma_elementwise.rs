use super::*;

#[mlir::op(
    "gpu.subgroup_mma_elementwise",
    format = "$opType $args attr-dict `:` functional-type($args, $res)",
    traits(Pure, AnyTypeOf<GPU_MMAMatrix>(args, res))
)]
pub struct SubgroupMmaElementwiseOp {
    pub args: Vec<ValueId>,
    #[name = "opType"]
    pub op_type: MmaElementwiseOp,
    pub res: Ty,
}
