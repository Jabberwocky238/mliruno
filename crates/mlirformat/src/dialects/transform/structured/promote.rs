use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.promote",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), I64ArrayAttr(operands_to_promote), I64Attr(alignment))
)]
pub struct PromoteOp {
    pub target: ValueId,
    #[attr(default = "[]")]
    pub operands_to_promote: Option<Attr>,
    #[attr(default = "[]")]
    pub use_full_tile_buffers: Option<Attr>,
    pub use_full_tiles_by_default: bool,
    pub use_original_subview_size: bool,
    pub use_alloca: bool,
    pub memory_space: Option<Attr>,
    pub mapping: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub transformed: Ty,
}

impl<'a> IRParse<'a> for PromoteOp {
    fn ir_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        syntax::parse_semi_op(p, ssa, "transform.structured.promote", false)
    }
}

impl IRPrint for PromoteOp {
    fn ir_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        syntax::print_semi_op(p, ssa, self, &[("operands_to_promote", "[]"), ("use_full_tile_buffers", "[]")])
    }
}
