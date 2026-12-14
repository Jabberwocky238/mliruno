use super::*;

#[mlir::op(
    "transform.structured.eliminate_empty_tensors",
    format = "$target attr-dict `:` type($target)",
    traits(TransformHandleTypeInterface(target))
)]
pub struct EliminateLinalgOpAnchoredEmptyTensorsOp {
    pub target: ValueId,
}
