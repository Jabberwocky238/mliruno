use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.maximum",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative, NoMemoryEffect, ResultsBroadcastableShape, SameOperandsAndResultElementType, SameOperandsAndResultRank, TosaElementwiseOperator, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor>(input1, input2, output))
)]
pub struct MaximumOp {
    pub input1: ValueId,
    pub input2: ValueId,
    #[attr(default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for MaximumOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.maximum", "nan_mode")
    }
}

impl IRPrint for MaximumOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(ssa.interners()), true)
    }
}
