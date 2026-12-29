use super::*;

use mlircontext::Attr;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字，`nan_mode = PROPAGATE` 省略）、`:` 函数类型
#[mlir::op(
    "tosa.clamp",
    traits(Pure, SameOperandsAndResultElementType, SameOperandsAndResultShape, AnyTypeOf<Tosa_Tensor>(input, output), AnyAttrOf<(Tosa_IntOrFloatAttr,)>(min_val, max_val))
)]
pub struct ClampOp {
    pub input: ValueId,
    pub min_val: Attr,
    pub max_val: Attr,
    #[attr(default = "PROPAGATE")]
    pub nan_mode: NanPropagationMode,
    pub output: Ty,
}

impl<'a> IRParse<'a> for ClampOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, NanPropagationMode>(ssa, p, "tosa.clamp", "nan_mode")
    }
}

impl IRPrint for ClampOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, true)
    }
}
