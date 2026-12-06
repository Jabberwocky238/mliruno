use super::*;

#[mlir::op(
    "tosa.variable_write",
    format = "$name attr-dict `,` $input1 `:` type($input1)",
    traits(TosaResolvableShapeOperands)
)]
pub struct VariableWriteOp {
    #[attr(symbol)]
    pub name: Attribute<'static>,
    #[slot(input1_ty)]
    pub input1: ValueId,
    pub input1_ty: Type<'static>,
}
