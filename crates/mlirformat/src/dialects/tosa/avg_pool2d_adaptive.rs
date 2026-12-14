use super::*;

#[mlir::op(
    "tosa.avg_pool2d_adaptive",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor4D>(input, output), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input_zp, output_zp), AnyTypeOf<Rank2TosaShape>(kernel, stride), AnyTypeOf<Rank4TosaShape>(pad))
)]
pub struct AvgPool2dAdaptiveOp {
    pub input: ValueId,
    pub input_zp: ValueId,
    pub output_zp: ValueId,
    pub kernel: ValueId,
    pub stride: ValueId,
    pub pad: ValueId,
    pub acc_type: Attribute<'static>,
    pub output: Type<'static>,
}
