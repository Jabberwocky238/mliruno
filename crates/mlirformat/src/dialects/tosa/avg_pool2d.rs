use super::*;

use mlircontext::Attr;

#[mlir::op(
    "tosa.avg_pool2d",
    format = "operands attr-dict `:` functional-type(operands, results)",
    traits(NoMemoryEffect, AnyTypeOf<Tosa_Tensor4D>(input, output), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input_zp, output_zp), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<2>>(kernel, stride), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<4>>(pad))
)]
pub struct AvgPool2dOp {
    pub input: ValueId,
    pub input_zp: ValueId,
    pub output_zp: ValueId,
    pub kernel: Attr,
    pub stride: Attr,
    pub pad: Attr,
    pub acc_type: Attr,
    pub output: Ty,
}
