use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.resize",
    traits(Pure, AnyTypeOf<Tosa_Tensor4D>(input, output), AnyTypeOf<Rank4TosaShape>(scale), AnyTypeOf<Rank2TosaShape>(offset, border))
)]
pub struct ResizeOp {
    pub input: ValueId,
    pub scale: ValueId,
    pub offset: ValueId,
    pub border: ValueId,
    pub mode: ResizeMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for ResizeOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, ResizeMode>(ssa, p, "tosa.resize", "mode")
    }
}

impl IRPrint for ResizeOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, false)
    }
}
