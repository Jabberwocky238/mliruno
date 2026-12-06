use super::*;

#[mlir::op(
    "transform.bufferization.eliminate_empty_tensors",
    format = "$target attr-dict `:` type($target)"
)]
pub struct EliminateEmptyTensorsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
