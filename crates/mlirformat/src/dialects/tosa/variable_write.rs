use super::*;

#[mlir::op(
    "tosa.variable_write",
    format = "$name attr-dict `,` $input1 `:` type($input1)",
    traits(TosaResolvableShapeOperands)
)]
pub struct VariableWriteOp {
    #[attr(symbol)]
    pub name: Attribute<'static>,
    pub input1: ValueId,
}
