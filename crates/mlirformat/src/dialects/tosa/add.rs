use super::*;

#[mlir::op(
    "tosa.add",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(IsCommutative, NoMemoryEffect, SameOperandsAndResultElementType, AnyTypeOf<Tosa_Tensor>(input1, input2, output))
)]
pub struct AddOp {
    pub input1: ValueId,
    pub input2: ValueId,
    pub output: Ty,
}
