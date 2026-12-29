use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.specialize",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), BoolAttr(emit_category))
)]
pub struct SpecializeOp {
    pub target: ValueId,
    #[attr(default = "false")]
    pub emit_category: Option<Attr>,
    pub transformed: Ty,
}

impl<'a> IRParse<'a> for SpecializeOp {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        syntax::parse_semi_op(p, ssa, "transform.structured.specialize", false)
    }
}

impl IRPrint for SpecializeOp {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        syntax::print_semi_op(p, ssa, self, &[("emit_category", "false")])
    }
}
