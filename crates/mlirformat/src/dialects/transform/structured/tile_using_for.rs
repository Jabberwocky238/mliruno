use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target `tile_sizes` custom<DynamicIndexList>( $dynamic_sizes, $static_sizes, $scalable_sizes) (`interchange` `=` $interchange^)? (`inner_tile_alignments` `=` custom<InnerTileAlignmentArray>($inner_tile_alignments)^)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.tile_using_for",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(tiled_linalg_op), TransformHandleTypeInterface(loops), TileUsingFor(dynamic_sizes, static_sizes, scalable_sizes, inner_tile_alignments, loops), DenseI64ArrayAttr(static_sizes), DenseI64ArrayAttr(interchange), DenseBoolArrayAttr(scalable_sizes), DenseI64ArrayAttr(inner_tile_alignments))
)]
pub struct TileUsingForOp {
    pub target: ValueId,
    pub dynamic_sizes: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_sizes: Option<Attr>,
    #[attr(dense = "i64")]
    pub interchange: Option<Attr>,
    #[attr(dense = "i1")]
    pub scalable_sizes: Option<Attr>,
    #[attr(dense = "i64")]
    pub inner_tile_alignments: Option<Attr>,
    pub tiled_linalg_op: Ty,
    pub loops: Vec<Ty>,
}

impl<'a> IRParse<'a> for TileUsingForOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.tile_using_for", false);
        let target = p.value(ssa)?;
        if !p.eat_kw("tile_sizes") {
            return p.err("expected `tile_sizes`");
        }
        let sizes = f.scalable_list(p, ssa, "static_sizes", "scalable_sizes")?;
        f.opt_ints(p, "interchange", 64)?;
        f.alignments(p)?;
        f.operand(target);
        f.operands(&sizes);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for TileUsingForOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let sizes = syntax::show_index_list(p, &self.dynamic_sizes, syntax::ints(itn, self.static_sizes), &syntax::bools(itn, self.scalable_sizes));
        let mut out = format!(" {} tile_sizes {sizes}", p.value(self.target));
        out.push_str(&syntax::show_opt_ints(itn, "interchange", self.interchange));
        out.push_str(&syntax::show_opt_alignments(itn, self.inner_tile_alignments));
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["static_sizes", "scalable_sizes", "interchange", "inner_tile_alignments"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

impl TileUsingForOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
