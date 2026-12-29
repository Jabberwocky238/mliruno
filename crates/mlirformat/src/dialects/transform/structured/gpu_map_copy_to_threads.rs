use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.structured.gpu.map_copy_to_threads",
    format = "$target `total_num_threads` `=` $total_num_threads `desired_bit_alignment` `=` $desired_bit_alignment attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(forall_op), TransformHandleTypeInterface(tiled_op), I64Attr(total_num_threads), I64Attr(desired_bit_alignment))
)]
pub struct MapCopyToThreadsOp {
    pub target: ValueId,
    #[attr(int = "i64")]
    pub total_num_threads: Attr,
    #[attr(int = "i64")]
    pub desired_bit_alignment: Attr,
    pub forall_op: Ty,
    pub tiled_op: Ty,
}
