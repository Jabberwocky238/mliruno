use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.max_pool2d",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_Tensor4D>(input, output), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<2>>(kernel, stride), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<4>>(pad))
)]
pub struct MaxPool2dOp {
    pub input: ValueId,
    pub kernel: Attribute<'static>,
    pub stride: Attribute<'static>,
    pub pad: Attribute<'static>,
    #[attr(default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for MaxPool2dOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.max_pool2d", "nan_mode")
    }
}

impl IRPrint for MaxPool2dOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(ssa.interners()), true)
    }
}
