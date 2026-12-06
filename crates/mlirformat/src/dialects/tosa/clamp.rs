use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.clamp",
    results(output),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, SameOperandsAndResultShape, TosaElementwiseOperator, TosaResolvableShapeOperands)
)]
pub struct ClampOp {
    #[slot(input_ty)]
    pub input: ValueId,
    pub min_val: Attribute<'static>,
    pub max_val: Attribute<'static>,
    #[attr(dialect = "tosa.nan_mode", default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub input_ty: Type<'static>,
    pub output: Type<'static>,
}

impl<'a> IRParse<'a> for ClampOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.clamp", "nan_mode")
    }
}

impl IRPrint for ClampOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), true)
    }
}
