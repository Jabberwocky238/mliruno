use super::*;

#[mlir::op(
    "transform.bufferization.buffer_loop_hoisting",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct BufferLoopHoistingOp {
    pub target: ValueId,
}
