use super::*;

#[mlir::op(
    "transform.select",
    format = "$op_name `in` $target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, NavigationTransformOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(result), StrAttr(op_name))
)]
pub struct SelectOp {
    pub target: ValueId,
    pub op_name: Attribute<'static>,
    pub result: Type<'static>,
}
