use super::*;

#[mlir::op(
    "transform.dlti.query",
    format = "$keys `at` $target attr-dict `:` functional-type(operands, results)",
    traits(TransformOpInterface, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformParamTypeInterface(associated_attr), ArrayAttr(keys))
)]
pub struct QueryOp {
    pub target: ValueId,
    pub keys: Attribute<'static>,
    pub associated_attr: Type<'static>,
}
