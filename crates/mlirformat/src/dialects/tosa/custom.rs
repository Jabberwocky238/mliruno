use super::*;

#[mlir::op(
    "tosa.custom",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(TosaResolvableShapeOperands, StrAttr(operator_name, domain_name, implementation_attrs), AnyTypeOf<Tosa_Tensor>(input_list, output_list))
)]
pub struct CustomOp {
    pub operator_name: Attribute<'static>,
    pub domain_name: Attribute<'static>,
    pub implementation_attrs: Attribute<'static>,
    pub input_list: Vec<ValueId>,
    pub output_list: Vec<Type<'static>>,
}
