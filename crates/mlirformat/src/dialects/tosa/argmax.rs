use super::*;

use mlircontext::Attr;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.argmax",
    traits(NoMemoryEffect, AnyTypeOf<Tosa_TensorAtLeast1D>(input), I32Attr(axis), AnyTypeOf<Tosa_Tensor>(output), ArgMaxAxis(input, axis, output))
)]
pub struct ArgmaxOp {
    pub input: ValueId,
    pub axis: Attr,
    #[attr(default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for ArgmaxOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, NanPropagationMode>(ssa, p, "tosa.argmax", "nan_mode")
    }
}

impl IRPrint for ArgmaxOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, true)
    }
}
