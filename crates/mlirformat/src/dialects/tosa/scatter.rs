use super::*;

#[mlir::op(
    "tosa.scatter",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor3D>(values_in, input, values_out), AnyTypeOf<Tosa_IndexTensor2D>(indices))
)]
pub struct ScatterOp {
    pub values_in: ValueId,
    pub indices: ValueId,
    pub input: ValueId,
    pub values_out: Type<'static>,
}
