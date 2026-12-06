use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.reduce_max",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct ReduceMaxOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub axis: Attribute<'static>,
    #[attr(dialect = "tosa.nan_mode", default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}

impl<'a> IRParse<'a> for ReduceMaxOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.reduce_max", "nan_mode")
    }
}

impl IRPrint for ReduceMaxOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), true)
    }
}
