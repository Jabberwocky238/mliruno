use super::*;

#[mlir::op(
    "transform.loop.outline",
    format = "$target attr-dict `:` functional-type(operands, results)",
    results(function, call),
    traits(FunctionalStyleTransformOpTrait)
)]
pub struct LoopOutlineOp {
    #[slot(target_ty)]
    pub target: ValueId,
    pub func_name: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub function: Type<'static>,
    pub call: Type<'static>,
}
