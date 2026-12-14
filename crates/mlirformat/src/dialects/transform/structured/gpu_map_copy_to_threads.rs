use super::*;

#[mlir::op(
    "transform.structured.gpu.map_copy_to_threads",
    format = "$target `total_num_threads` `=` $total_num_threads `desired_bit_alignment` `=` $desired_bit_alignment attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(forall_op), TransformHandleTypeInterface(tiled_op), I64Attr(total_num_threads), I64Attr(desired_bit_alignment))
)]
pub struct MapCopyToThreadsOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub total_num_threads: Attribute<'static>,
    #[attr(int = "i64")]
    pub desired_bit_alignment: Attribute<'static>,
    pub forall_op: Type<'static>,
    pub tiled_op: Type<'static>,
}
