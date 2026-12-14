use super::*;

#[mlir::op(
    "tosa.transpose",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_TensorAtLeast1D>(input1, output), DenseI32ArrayAttr(perms), TransposePerms(input1, perms, output))
)]
pub struct TransposeOp {
    pub input1: ValueId,
    pub perms: Attribute<'static>,
    pub output: Type<'static>,
}
