use super::*;

#[mlir::op(
    "transform.loop.promote_if_one_iteration",
    format = "$target attr-dict `:` type($target)",
    traits(TransformEachOpTrait)
)]
pub struct LoopPromoteIfOneIterationOp {
    pub target: ValueId,
}
