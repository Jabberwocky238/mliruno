use super::*;

#[mlir::op(
    "transform.loop.peel",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(peeled_loop), TransformHandleTypeInterface(remainder_loop))
)]
pub struct LoopPeelOp {
    pub target: ValueId,
    #[attr(default = "false")]
    pub peel_front: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub fail_if_already_divisible: Option<Attribute<'static>>,
    pub peeled_loop: Type<'static>,
    pub remainder_loop: Type<'static>,
}
