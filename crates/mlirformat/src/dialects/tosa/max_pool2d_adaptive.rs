use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.max_pool2d_adaptive",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor4D>(input, output), AnyTypeOf<Rank2TosaShape>(kernel, stride), AnyTypeOf<Rank4TosaShape>(pad))
)]
pub struct MaxPool2dAdaptiveOp {
    pub input: ValueId,
    pub kernel: ValueId,
    pub stride: ValueId,
    pub pad: ValueId,
    #[attr(default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for MaxPool2dAdaptiveOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.max_pool2d_adaptive", "nan_mode")
    }
}

impl IRPrint for MaxPool2dAdaptiveOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(ssa.interners()), true)
    }
}
