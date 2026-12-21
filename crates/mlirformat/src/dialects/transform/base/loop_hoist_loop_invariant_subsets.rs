use super::*;

#[mlir::op(
    "transform.loop.hoist_loop_invariant_subsets",
    format = "$target attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target))
)]
pub struct HoistLoopInvariantSubsetsOp {
    pub target: ValueId,
}
