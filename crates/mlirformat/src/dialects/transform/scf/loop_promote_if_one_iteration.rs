use super::*;

#[mlir::op(
    "transform.loop.promote_if_one_iteration",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target))
)]
pub struct LoopPromoteIfOneIterationOp {
    pub target: ValueId,
}
