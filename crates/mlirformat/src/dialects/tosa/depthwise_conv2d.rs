use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.depthwise_conv2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, SameVariadicOperandSize, AnyTypeOf<Tosa_Tensor4D>(input, weight, output), AnyTypeOf<Tosa_Tensor1D>(bias), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input_zp, weight_zp), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<4>>(pad), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<2>>(stride, dilation), BoolAttr(local_bound))
)]
pub struct DepthwiseConv2dOp {
    pub input: ValueId,
    pub weight: ValueId,
    pub bias: ValueId,
    pub input_zp: ValueId,
    pub weight_zp: ValueId,
    pub pad: Attr,
    pub stride: Attr,
    pub dilation: Attr,
    pub acc_type: Attr,
    pub local_bound: Option<Attr>,
    pub output: Ty,
}
