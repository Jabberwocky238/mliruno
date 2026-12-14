use super::*;

#[mlir::op(
    "transform.loop.peel",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(peeled_loop), TransformHandleTypeInterface(remainder_loop), BoolAttr(peel_front), BoolAttr(fail_if_already_divisible))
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
