use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.rescale",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input, output), AnyTypeOf<Tosa_1DInt16Or32Tensor>(multiplier), AnyTypeOf<Tosa_1DInt8Tensor>(shift), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input_zp, output_zp), BoolAttr(scale32, per_channel, input_unsigned, output_unsigned))
)]
pub struct RescaleOp {
    pub input: ValueId,
    pub multiplier: ValueId,
    pub shift: ValueId,
    pub input_zp: ValueId,
    pub output_zp: ValueId,
    pub scale32: Attribute<'static>,
    pub rounding_mode: RoundingMode,
    pub per_channel: Attribute<'static>,
    pub input_unsigned: Attribute<'static>,
    pub output_unsigned: Attribute<'static>,
    pub output: Ty,
}

impl<'a> IRParse<'a> for RescaleOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.rescale", "rounding_mode")
    }
}

impl IRPrint for RescaleOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(ssa.interners()), false)
    }
}
