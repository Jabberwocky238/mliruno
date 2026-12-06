use super::*;

use super::super::syntax;

/// MLIR 的格式：`$target attr-dict-with-keyword regions `:` custom<SemiFunctionType>(type($target), type($replacement), "false")`
#[mlir::op(
    "transform.structured.replace",
    results(replacement),
    traits(HasOnlyGraphRegion, IsIsolatedFromAbove, NoTerminator, ReportTrackingListenerFailuresOpTrait, SingleBlock)
)]
pub struct ReplaceOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[region]
    pub body_region: RegionId,
    pub target_ty: Type<'static>,
    pub replacement: Type<'static>,
}

impl<'a> IRParse<'a> for ReplaceOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.replace", false);
        let v = p.value(ssa)?;
        f.operand(v);
        let a = p.opt_attributes()?;
        f.attrs(a);
        let r = p.region(ctx, ssa)?;
        f.region(r);
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, false)?;
        p.typed(ssa, v, arg);
        f.results(results);
        f.finish(p)
    }
}

impl IRPrint for ReplaceOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let d = syntax::dict(p, &s, &[], &[], true);
        format!(" {}{d} {} : {}", p.value(self.target), p.region(ctx, ssa, self.body_region, true), syntax::show_semi(ssa.value_type(self.target), core::slice::from_ref(&self.replacement)))
    }
}
