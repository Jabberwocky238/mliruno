use super::*;

#[mlir::op(
    "tosa.avg_pool2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct AvgPool2dOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub kernel: Attribute<'static>,
    pub stride: Attribute<'static>,
    pub pad: Attribute<'static>,
    pub acc_type: Attribute<'static>,
    pub input_ty: Type<'static>,
    pub input_zp_ty: Type<'static>,
    pub output_zp_ty: Type<'static>,
    pub output: Type<'static>,
}
