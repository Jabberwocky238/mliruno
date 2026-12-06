use super::*;

#[mlir::op(
    "transform.scf.take_assumed_branch",
    format = "$target (`take_else_branch` $take_else_branch^)? attr-dict `:` functional-type(operands, results)",
    traits(TransformEachOpTrait)
)]
pub struct TakeAssumedBranchOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr]
    pub take_else_branch: bool,
    pub target_ty: Type<'static>,
}
