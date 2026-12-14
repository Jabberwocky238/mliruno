use super::*;

#[mlir::op(
    "transform.scf.take_assumed_branch",
    format = "$target (`take_else_branch` $take_else_branch^)? attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformEachOpTrait, TransformHandleTypeInterface(target))
)]
pub struct TakeAssumedBranchOp {
    pub target: ValueId,
    pub take_else_branch: bool,
}
