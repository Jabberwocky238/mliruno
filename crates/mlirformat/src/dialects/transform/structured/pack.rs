use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target `packed_sizes` `=` custom<DynamicIndexList>($packed_sizes, $static_packed_sizes) attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.pack",
    results(packed_op),
    traits(ReportTrackingListenerFailuresOpTrait)
)]
pub struct PackOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(packed_sizes_ty)]
    pub packed_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub static_packed_sizes: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
    pub packed_sizes_ty: Vec<Type<'static>>,
    pub packed_op: Type<'static>,
}

impl<'a> IRParse<'a> for PackOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.pack", false);
        let target = p.value(ssa)?;
        if !p.eat_kw("packed_sizes") {
            return p.err("expected `packed_sizes`");
        }
        p.expect("=")?;
        let sizes = f.index_list(p, ssa, "static_packed_sizes")?;
        f.operand(target);
        f.operands(&sizes);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(p)
    }
}

impl IRPrint for PackOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let d = syntax::dict(p, &s, &["static_packed_sizes"], &[], false);
        format!(" {} packed_sizes = {}{d}{}", p.value(self.target), syntax::show_list(p, &self.packed_sizes, self.static_packed_sizes.as_ref()), syntax::show_fn(ssa, &s))
    }
}
