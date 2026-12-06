use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target oilist( `tile_sizes` custom<PackedOrDynamicIndexList>($packed_tile_sizes, $tile_sizes, $static_tile_sizes) | `interchange` custom<DynamicIndexList>($tile_interchange, $static_tile_interchange) ) (`inner_tile_alignments` `=` custom<InnerTileAlignmentArray>($inner_tile_alignments)^)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.fuse",
    results(transformed, loops),
    traits(AttrSizedOperandSegments, ReportTrackingListenerFailuresOpTrait)
)]
pub struct FuseOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(tile_sizes_ty)]
    pub tile_sizes: Vec<ValueId>,
    #[slot(tile_interchange_ty)]
    pub tile_interchange: Vec<ValueId>,
    #[slot(packed_tile_sizes_ty)]
    pub packed_tile_sizes: Option<ValueId>,
    #[attr(dense = "i64")]
    pub static_tile_sizes: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_tile_interchange: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub inner_tile_alignments: Option<Attribute<'static>>,
    #[attr]
    pub apply_cleanup: bool,
    #[attr]
    pub use_forall: bool,
    pub target_ty: Type<'static>,
    pub tile_sizes_ty: Vec<Type<'static>>,
    pub tile_interchange_ty: Vec<Type<'static>>,
    pub packed_tile_sizes_ty: Option<Type<'static>>,
    pub transformed: Type<'static>,
    pub loops: Vec<Type<'static>>,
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
        f.finish(p)
    }
}

impl IRPrint for FuseOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let mut out = format!(" {}", p.value(self.target));
        if self.packed_tile_sizes.is_some() || self.static_tile_sizes.is_some() {
            out.push_str(&format!(" tile_sizes {}", syntax::show_packed(p, self.packed_tile_sizes, &self.tile_sizes, &syntax::ints(self.static_tile_sizes.as_ref()))));
        }
        if self.static_tile_interchange.is_some() {
            out.push_str(&format!(" interchange {}", syntax::show_list(p, &self.tile_interchange, self.static_tile_interchange.as_ref())));
        }
        out.push_str(&syntax::show_opt_alignments(&self.inner_tile_alignments));
        out.push_str(&syntax::dict(p, &s, &["static_tile_sizes", "static_tile_interchange", "inner_tile_alignments"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }

    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
