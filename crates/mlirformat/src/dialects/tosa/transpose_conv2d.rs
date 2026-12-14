use super::*;

#[mlir::op(
    "tosa.transpose_conv2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, SameVariadicOperandSize, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor4D>(input, weight, output), AnyTypeOf<Tosa_Tensor1D>(bias), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input_zp, weight_zp), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<4>>(out_pad), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<2>>(stride), BoolAttr(local_bound))
)]
pub struct TransposeConv2dOp {
    pub input: ValueId,
    pub weight: ValueId,
    pub bias: ValueId,
    pub input_zp: ValueId,
    pub weight_zp: ValueId,
    pub out_pad: Attribute<'static>,
    pub stride: Attribute<'static>,
    pub acc_type: Attribute<'static>,
    pub local_bound: Option<Attribute<'static>>,
    pub output: Type<'static>,
}
