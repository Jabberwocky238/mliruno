use super::*;

#[mlir::op(
    "tosa.custom",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(TosaResolvableShapeOperands)
)]
pub struct CustomOp {
    pub operator_name: Attribute<'static>,
    pub domain_name: Attribute<'static>,
    pub implementation_attrs: Attribute<'static>,
    pub input_list: Vec<ValueId>,
    pub output_list: Vec<Type<'static>>,
}
