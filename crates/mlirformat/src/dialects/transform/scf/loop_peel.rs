use super::*;

#[mlir::op(
    "transform.loop.peel",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(peeled_loop, remainder_loop),
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait)
)]
pub struct LoopPeelOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "false")]
    pub peel_front: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub fail_if_already_divisible: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub peeled_loop: Type<'static>,
    pub remainder_loop: Type<'static>,
}
