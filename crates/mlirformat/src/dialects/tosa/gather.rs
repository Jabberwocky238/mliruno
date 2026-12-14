use super::*;

#[mlir::op(
    "tosa.gather",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor3D>(values, output), AnyTypeOf<Tosa_IndexTensor2D>(indices))
)]
pub struct GatherOp {
    pub values: ValueId,
    pub indices: ValueId,
    pub output: Type<'static>,
}
