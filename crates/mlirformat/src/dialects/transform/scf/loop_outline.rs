use super::*;

#[mlir::op(
    "transform.loop.outline",
    format = "$target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(function), TransformHandleTypeInterface(call), StrAttr(func_name))
)]
pub struct LoopOutlineOp {
    pub target: ValueId,
    pub func_name: Attribute<'static>,
    pub function: Type<'static>,
    pub call: Type<'static>,
}
