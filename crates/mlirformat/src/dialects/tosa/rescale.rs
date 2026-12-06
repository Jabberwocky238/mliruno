use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.rescale",
    results(output),
    traits(TosaResolvableShapeOperands)
)]
pub struct RescaleOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(multiplier_ty)]
    pub multiplier: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    #[slot(input_zp_ty)]
    pub input_zp: ValueId,
    #[slot(output_zp_ty)]
    pub output_zp: ValueId,
    pub scale32: Attribute<'static>,
    #[attr(dialect = "tosa.rounding_mode")]
    pub rounding_mode: RoundingMode,
    pub per_channel: Attribute<'static>,
    pub input_unsigned: Attribute<'static>,
    pub output_unsigned: Attribute<'static>,
    pub input_ty: Type<'static>,
    pub multiplier_ty: Type<'static>,
    pub shift_ty: Type<'static>,
    pub input_zp_ty: Type<'static>,
    pub output_zp_ty: Type<'static>,
    pub output: Type<'static>,
}

impl<'a> IRParse<'a> for RescaleOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.rescale", "rounding_mode")
    }
}

impl IRPrint for RescaleOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), false)
    }
}
