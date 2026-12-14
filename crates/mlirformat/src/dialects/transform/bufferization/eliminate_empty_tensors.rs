use super::*;

#[mlir::op(
    "transform.bufferization.eliminate_empty_tensors",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target))
)]
pub struct EliminateEmptyTensorsOp {
    pub target: ValueId,
}
