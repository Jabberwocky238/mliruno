use super::*;

#[mlir::op(
    "tosa.avg_pool2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor4D>(input, output), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input_zp, output_zp), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<2>>(kernel, stride), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<4>>(pad))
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
