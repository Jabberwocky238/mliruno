use super::*;

#[mlir::op(
    "tosa.avg_pool2d_adaptive",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct AvgPool2dAdaptiveOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    #[slot(kernel_ty)]
    pub kernel: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(pad_ty)]
    pub pad: ValueId,
    pub acc_type: Attribute<'static>,
    pub input_ty: Type<'static>,
    pub input_zp_ty: Type<'static>,
    pub output_zp_ty: Type<'static>,
    pub kernel_ty: Type<'static>,
    pub stride_ty: Type<'static>,
    pub pad_ty: Type<'static>,
    pub output: Type<'static>,
}
