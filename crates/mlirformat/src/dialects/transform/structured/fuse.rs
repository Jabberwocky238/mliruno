use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target oilist( `tile_sizes` custom<PackedOrDynamicIndexList>($packed_tile_sizes, $tile_sizes, $static_tile_sizes) | `interchange` custom<DynamicIndexList>($tile_interchange, $static_tile_interchange) ) (`inner_tile_alignments` `=` custom<InnerTileAlignmentArray>($inner_tile_alignments)^)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.fuse",
    traits(TransformOpInterface, AttrSizedOperandSegments, ReportTrackingListenerFailuresOpTrait, DenseI64ArrayAttr(static_tile_sizes), DenseI64ArrayAttr(static_tile_interchange), DenseI64ArrayAttr(inner_tile_alignments))
)]
pub struct FuseOp {
    pub target: ValueId,
    pub tile_sizes: Vec<ValueId>,
    pub tile_interchange: Vec<ValueId>,
    pub packed_tile_sizes: Option<ValueId>,
    #[attr(dense = "i64")]
    pub static_tile_sizes: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_tile_interchange: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub inner_tile_alignments: Option<Attribute<'static>>,
    pub apply_cleanup: bool,
    pub use_forall: bool,
    pub transformed: Ty,
    pub loops: Vec<Ty>,
}

impl<'a> IRParse<'a> for FuseOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.fuse", true);
        let target = p.value(ssa)?;
        let (mut packed, mut sizes, mut inter) = (None, Vec::new(), Vec::new());
        loop {
            if p.eat_kw("tile_sizes") {
                (packed, sizes) = f.packed_list(p, ssa, "static_tile_sizes")?;
            } else if p.eat_kw("interchange") {
                inter = f.index_list(p, ssa, "static_tile_interchange")?;
            } else {
                break;
            }
        }
        f.operand(target);
        f.operands(&sizes);
        f.operands(&inter);
        f.opt_operand(packed);
        f.alignments(p)?;
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for FuseOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let mut out = format!(" {}", p.value(self.target));
        if self.packed_tile_sizes.is_some() || self.static_tile_sizes.is_some() {
            out.push_str(&format!(" tile_sizes {}", syntax::show_packed(p, self.packed_tile_sizes, &self.tile_sizes, &syntax::ints(self.static_tile_sizes.as_ref()))));
        }
        if self.static_tile_interchange.is_some() {
            out.push_str(&format!(" interchange {}", syntax::show_list(p, &self.tile_interchange, self.static_tile_interchange.as_ref())));
        }
        out.push_str(&syntax::show_opt_alignments(&self.inner_tile_alignments));
        out.push_str(&syntax::dict(p, ssa.interners(), &s, &["static_tile_sizes", "static_tile_interchange", "inner_tile_alignments"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

impl FuseOp {
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
