use super::*;

#[mlir::op(
    "gpu.subgroup_mma_compute",
    format = "$opA`,` $opB`,` $opC attr-dict `:` type($opA)`,` type($opB) `->` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(op_c, res))
)]
pub struct SubgroupMmaComputeOp {
    #[name = "opA"]
    pub op_a: ValueId,
    #[name = "opB"]
    pub op_b: ValueId,
    #[name = "opC"]
    pub op_c: ValueId,
    pub a_transpose: bool,
    pub b_transpose: bool,
    pub res: Type<'static>,
}
