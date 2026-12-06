use super::*;

#[mlir::op(
    "transform.structured.eliminate_empty_tensors",
    format = "$target attr-dict `:` type($target)"
)]
pub struct EliminateLinalgOpAnchoredEmptyTensorsOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
