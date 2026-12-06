use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.conv2d_block_scaled",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct Conv2dBlockScaledOp {
    #[slot(input_data_ty)]
    pub input_data: ValueId,
    #[slot(input_scale_ty)]
    pub input_scale: ValueId,
    #[slot(weight_data_ty)]
    pub weight_data: ValueId,
    #[slot(weight_scale_ty)]
    pub weight_scale: ValueId,
    #[slot(bias_ty)]
    pub bias: ValueId,
    #[slot(pad_ty)]
    pub pad: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(dilation_ty)]
    pub dilation: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: BlockSize,
    pub input_data_ty: Type<'static>,
    pub input_scale_ty: Type<'static>,
    pub weight_data_ty: Type<'static>,
    pub weight_scale_ty: Type<'static>,
    pub bias_ty: Type<'static>,
    pub pad_ty: Type<'static>,
    pub stride_ty: Type<'static>,
    pub dilation_ty: Type<'static>,
    pub output: Type<'static>,
}

impl<'a> IRParse<'a> for Conv2dBlockScaledOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.conv2d_block_scaled", "block_size")
    }
}

impl IRPrint for Conv2dBlockScaledOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), false)
    }
}
