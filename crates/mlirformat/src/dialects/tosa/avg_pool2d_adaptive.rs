use super::*;

#[mlir::op(
    "tosa.avg_pool2d_adaptive",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands)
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
