use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target oilist( `num_threads` custom<PackedOrDynamicIndexList>($packed_num_threads, $num_threads, $static_num_threads) | `tile_sizes` custom<PackedOrDynamicIndexList>($packed_tile_sizes, $tile_sizes, $static_tile_sizes)) (`(` `mapping` `=` $mapping^ `)`)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.tile_using_forall",
    results(tiled_op, forall_op),
    traits(AttrSizedOperandSegments, ReportTrackingListenerFailuresOpTrait)
)]
pub struct TileUsingForallOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(num_threads_ty)]
    pub num_threads: Vec<ValueId>,
    #[slot(tile_sizes_ty)]
    pub tile_sizes: Vec<ValueId>,
    #[slot(packed_num_threads_ty)]
    pub packed_num_threads: Option<ValueId>,
    #[slot(packed_tile_sizes_ty)]
    pub packed_tile_sizes: Option<ValueId>,
    #[attr(dense = "i64")]
    pub static_num_threads: Option<Attribute<'static>>,
    #[attr(dense = "i64")]
    pub static_tile_sizes: Option<Attribute<'static>>,
    pub mapping: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub num_threads_ty: Vec<Type<'static>>,
    pub tile_sizes_ty: Vec<Type<'static>>,
    pub packed_num_threads_ty: Option<Type<'static>>,
    pub packed_tile_sizes_ty: Option<Type<'static>>,
    pub tiled_op: Type<'static>,
    pub forall_op: Type<'static>,
}

impl<'a> IRParse<'a> for TileUsingForallOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.tile_using_forall", true);
        let target = p.value(ssa)?;
        let (mut pn, mut n, mut pt, mut t) = (None, Vec::new(), None, Vec::new());
        loop {
            if p.eat_kw("num_threads") {
                (pn, n) = f.packed_list(p, ssa, "static_num_threads")?;
            } else if p.eat_kw("tile_sizes") {
                (pt, t) = f.packed_list(p, ssa, "static_tile_sizes")?;
            } else {
                break;
            }
        }
        if p.eat("(") {
            if !p.eat_kw("mapping") {
                return p.err("expected `mapping`");
            }
            p.expect("=")?;
            let a = p.attr()?;
            f.attr("mapping", a);
            p.expect(")")?;
        }
        f.operand(target);
        f.operands(&n);
        f.operands(&t);
        f.opt_operand(pn);
        f.opt_operand(pt);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(p)
    }
}

impl IRPrint for TileUsingForallOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let mut out = format!(" {}", p.value(self.target));
        if self.packed_num_threads.is_some() || self.static_num_threads.is_some() {
            out.push_str(&format!(" num_threads {}", syntax::show_packed(p, self.packed_num_threads, &self.num_threads, &syntax::ints(self.static_num_threads.as_ref()))));
        }
        if self.packed_tile_sizes.is_some() || self.static_tile_sizes.is_some() {
            out.push_str(&format!(" tile_sizes {}", syntax::show_packed(p, self.packed_tile_sizes, &self.tile_sizes, &syntax::ints(self.static_tile_sizes.as_ref()))));
        }
        if let Some(m) = &self.mapping {
            out.push_str(&format!("(mapping = {m})"));
        }
        out.push_str(&syntax::dict(p, &s, &["static_num_threads", "static_tile_sizes", "mapping"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }

    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
