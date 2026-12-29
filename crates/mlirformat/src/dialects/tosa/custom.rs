use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.custom",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(StrAttr(operator_name, domain_name, implementation_attrs), AnyTypeOf<Tosa_Tensor>(input_list, output_list))
)]
pub struct CustomOp {
    pub operator_name: Attr,
    pub domain_name: Attr,
    pub implementation_attrs: Attr,
    pub input_list: Vec<ValueId>,
    pub output_list: Vec<Ty>,
}
