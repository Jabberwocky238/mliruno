use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.apply_scale",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, NoMemoryEffect, Scalarizable, Tensorizable, TosaResolvableShapeOperands, Vectorizable)
)]
pub struct ApplyScaleOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(multiplier_ty)]
    pub multiplier: ValueId,
    #[slot(shift_ty)]
    pub shift: ValueId,
    #[attr(dialect = "tosa.rounding_mode")]
    pub rounding_mode: RoundingMode,
    pub value_ty: Type<'static>,
    pub multiplier_ty: Type<'static>,
    pub shift_ty: Type<'static>,
    pub output: Type<'static>,
}

impl<'a> IRParse<'a> for ApplyScaleOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.apply_scale", "rounding_mode")
    }
}

impl IRPrint for ApplyScaleOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), false)
    }
}
