use super::*;

#[mlir::op(
    "tosa.variable_read",
    format = "$name attr-dict `:` type($output1)",
    traits(TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(output1))
)]
pub struct VariableReadOp {
    #[attr(symbol)]
    pub name: Attribute<'static>,
    pub output1: Type<'static>,
}
