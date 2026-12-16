use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.conv2d_block_scaled",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_MXFPDataTensor4D>(input_data, weight_data), AnyTypeOf<Tosa_MXFPScaleTensor4D>(input_scale, weight_scale), AnyTypeOf<Tosa_Tensor1D>(bias), AnyTypeOf<Rank4TosaShape>(pad), AnyTypeOf<Rank2TosaShape>(stride, dilation), AnyTypeOf<Tosa_Tensor4D>(output))
)]
pub struct Conv2dBlockScaledOp {
    pub input_data: ValueId,
    pub input_scale: ValueId,
    pub weight_data: ValueId,
    pub weight_scale: ValueId,
    pub bias: ValueId,
    pub pad: ValueId,
    pub stride: ValueId,
    pub dilation: ValueId,
    pub block_size: BlockSize,
    pub output: Ty,
}

impl<'a> IRParse<'a> for Conv2dBlockScaledOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.conv2d_block_scaled", "block_size")
    }
}

impl IRPrint for Conv2dBlockScaledOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(ssa.interners()), false)
    }
}
