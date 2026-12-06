use super::*;

#[mlir::op(
    "tosa.depthwise_conv2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(SameVariadicOperandSize, TosaResolvableShapeOperands)
)]
pub struct DepthwiseConv2dOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(weight_ty)]
    pub weight: ValueId,
    #[slot(bias_ty)]
    pub bias: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(weight_zp_ty)]
    pub weight_zp: ValueId,
    pub pad: Attribute<'static>,
    pub stride: Attribute<'static>,
    pub dilation: Attribute<'static>,
    pub acc_type: Attribute<'static>,
    pub local_bound: Option<Attribute<'static>>,
    pub input_ty: Type<'static>,
    pub weight_ty: Type<'static>,
    pub bias_ty: Type<'static>,
    pub input_zp_ty: Type<'static>,
    pub weight_zp_ty: Type<'static>,
    pub output: Type<'static>,
}
