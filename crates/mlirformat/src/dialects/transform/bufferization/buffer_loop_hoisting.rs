use super::*;

#[mlir::op(
    "transform.bufferization.buffer_loop_hoisting",
    format = "$target attr-dict `:` type($target)",
    traits(TransformEachOpTrait)
)]
pub struct BufferLoopHoistingOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub target_ty: Type<'static>,
}
