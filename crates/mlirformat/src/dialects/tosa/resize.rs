use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.resize",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ResizeOp {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(border_ty)]
    pub border: ValueId,
    #[attr(dialect = "tosa.resize_mode")]
    pub mode: ResizeMode,
    pub input_ty: Type<'static>,
    pub scale_ty: Type<'static>,
    pub offset_ty: Type<'static>,
    pub border_ty: Type<'static>,
    pub output: Type<'static>,
}

impl<'a> IRParse<'a> for ResizeOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.resize", "mode")
    }
}

impl IRPrint for ResizeOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), false)
    }
}
