use super::*;

#[mlir::op(
    "tosa.custom",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output_list),
    traits(TosaResolvableShapeOperands)
)]
pub struct CustomOp {
    pub operator_name: Attribute<'static>,
    pub domain_name: Attribute<'static>,
    pub implementation_attrs: Attribute<'static>,
    #[slot(input_list_ty)]
    pub input_list: Vec<ValueId>,
    pub input_list_ty: Vec<Type<'static>>,
    pub output_list: Vec<Type<'static>>,
}
