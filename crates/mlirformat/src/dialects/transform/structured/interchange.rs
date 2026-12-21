use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target (`iterator_interchange` `=` $iterator_interchange^)? attr-dict `:` custom<SemiFunctionType>(type($target), type($transformed), "false")`
#[mlir::op(
    "transform.structured.interchange",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformEachOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(transformed), Interchange(iterator_interchange), ConfinedAttr<DenseI64ArrayAttr, DenseArrayNonNegative>(iterator_interchange))
)]
pub struct InterchangeOp {
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub iterator_interchange: Option<Attribute<'static>>,
    pub transformed: Ty,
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
        }
        f.read_dict(p)?;
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, false)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(ssa, p)
    }
}

impl IRPrint for InterchangeOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let ic = match &self.iterator_interchange {
            Some(a) if !syntax::ints(Some(a)).is_empty() => format!(" iterator_interchange = {}", syntax::show_ints(a)),
            _ => String::new(),
        };
        let d = syntax::dict(p, ssa.interners(), &s, &["iterator_interchange"], &[], false);
        format!(" {}{ic}{d} : {}", p.value(self.target), syntax::show_semi(ssa.value(self.target).ty(), core::slice::from_ref(ssa.interners().legacy_type(self.transformed))))
    }
}
