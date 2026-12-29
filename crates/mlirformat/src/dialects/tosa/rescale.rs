use super::*;

use mlircontext::Attr;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.rescale",
    traits(NoMemoryEffect, AnyTypeOf<Tosa_Tensor>(input, output), AnyTypeOf<Tosa_1DInt16Or32Tensor>(multiplier), AnyTypeOf<Tosa_1DInt8Tensor>(shift), AnyTypeOf<Tosa_ScalarIntOrFloatTensor>(input_zp, output_zp), BoolAttr(scale32, per_channel, input_unsigned, output_unsigned))
)]
pub struct RescaleOp {
    pub input: ValueId,
    pub multiplier: ValueId,
    pub shift: ValueId,
    pub input_zp: ValueId,
    pub output_zp: ValueId,
    pub scale32: Attr,
    pub rounding_mode: RoundingMode,
    pub per_channel: Attr,
    pub input_unsigned: Attr,
    pub output_unsigned: Attr,
    pub output: Ty,
}

impl<'a> IRParse<'a> for RescaleOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, RoundingMode>(ssa, p, "tosa.rescale", "rounding_mode")
    }
}

impl IRPrint for RescaleOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, false)
    }
}
