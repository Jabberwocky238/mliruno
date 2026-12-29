use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.apply_scale",
    traits(Pure, Elementwise, Scalarizable, Tensorizable, Vectorizable, AnyTypeOf<Tosa_IntLike>(value, multiplier, output), AnyTypeOf<Tosa_Int8Like>(shift))
)]
pub struct ApplyScaleOp {
    pub value: ValueId,
    pub multiplier: ValueId,
    pub shift: ValueId,
    pub rounding_mode: RoundingMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for ApplyScaleOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, RoundingMode>(ssa, p, "tosa.apply_scale", "rounding_mode")
    }
}

impl IRPrint for ApplyScaleOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, false)
    }
}
