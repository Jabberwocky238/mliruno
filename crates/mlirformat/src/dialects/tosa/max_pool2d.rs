use super::*;

use mlircontext::Attr;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.max_pool2d",
    traits(Pure, AnyTypeOf<Tosa_Tensor4D>(input, output), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<2>>(kernel, stride), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<4>>(pad))
)]
pub struct MaxPool2dOp {
    pub input: ValueId,
    pub kernel: Attr,
    pub stride: Attr,
    pub pad: Attr,
    #[attr(default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for MaxPool2dOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, NanPropagationMode>(ssa, p, "tosa.max_pool2d", "nan_mode")
    }
}

impl IRPrint for MaxPool2dOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, true)
    }
}
