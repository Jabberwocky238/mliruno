use super::*;

#[mlir::op(
    "gpu.subgroup_mma_compute",
    format = "$opA`,` $opB`,` $opC attr-dict `:` type($opA)`,` type($opB) `->` type($res)",
    results(res),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct SubgroupMmaComputeOp {
    #[slot(op_a_ty, name = "opA")]
    pub op_a: ValueId,
    #[slot(op_b_ty, name = "opB")]
    pub op_b: ValueId,
    #[slot(res, name = "opC")]
    pub op_c: ValueId,
    pub a_transpose: bool,
    pub b_transpose: bool,
    pub op_a_ty: Type<'static>,
    pub op_b_ty: Type<'static>,
    pub res: Type<'static>,
}
