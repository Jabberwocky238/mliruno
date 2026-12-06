use super::*;

#[mlir::op(
    "transform.structured.gpu.map_copy_to_threads",
    format = "$target `total_num_threads` `=` $total_num_threads `desired_bit_alignment` `=` $desired_bit_alignment attr-dict `:` functional-type(operands, results)",
    results(forall_op, tiled_op),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct MapCopyToThreadsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub total_num_threads: Attribute<'static>,
    #[attr(int = "i64")]
    pub desired_bit_alignment: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub forall_op: Type<'static>,
    pub tiled_op: Type<'static>,
}
