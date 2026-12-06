use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target (`iterator_interchange` `=` $iterator_interchange^)? attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.interchange",
    results(transformed),
    traits(FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait)
)]
pub struct InterchangeOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub iterator_interchange: Attribute<'static>,
    pub target_ty: Type<'static>,
    pub transformed: Type<'static>,
}

impl<'a> IRParse<'a> for InterchangeOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.interchange", false);
        let v = p.value(ssa)?;
        f.operand(v);
        if p.eat_kw("iterator_interchange") {
            p.expect("=")?;
            let a = syntax::read_ints(p, 64)?;
            f.attr("iterator_interchange", a);
        } else {
            f.attr("iterator_interchange", syntax::dense_i64(&[]));
        }
        f.read_dict(p)?;
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, false)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(p)
    }
}

impl IRPrint for InterchangeOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let ic = if syntax::ints(Some(&self.iterator_interchange)).is_empty() { String::new() } else { format!(" iterator_interchange = {}", syntax::show_ints(&self.iterator_interchange)) };
        let d = syntax::dict(p, &s, &["iterator_interchange"], &[], false);
        format!(" {}{ic}{d} : {}", p.value(self.target), syntax::show_semi(ssa.value_type(self.target), core::slice::from_ref(&self.transformed)))
    }
}
