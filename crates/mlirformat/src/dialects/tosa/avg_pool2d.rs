use super::*;

#[mlir::op(
    "tosa.avg_pool2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct AvgPool2dOp {
    pub input: ValueId,
    pub input_zp: ValueId,
    pub output_zp: ValueId,
    pub kernel: Attribute<'static>,
    pub stride: Attribute<'static>,
    pub pad: Attribute<'static>,
    pub acc_type: Attribute<'static>,
    pub output: Type<'static>,
}
