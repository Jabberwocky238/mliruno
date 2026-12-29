use super::*;

use mlircontext::Attr;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.reduce_min",
    traits(Pure, AnyTypeOf<Tosa_TensorAtLeast1D>(input, output), I32Attr(axis), ReduceAxis(input, axis, output))
)]
pub struct ReduceMinOp {
    pub input: ValueId,
    pub axis: Attr,
    #[attr(default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for ReduceMinOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, NanPropagationMode>(ssa, p, "tosa.reduce_min", "nan_mode")
    }
}

impl IRPrint for ReduceMinOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, true)
    }
}
