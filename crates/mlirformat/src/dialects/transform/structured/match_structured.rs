use super::*;

use crate::dialects::transform::syntax;
use crate::Const;

/// MLIR 的格式：`(`failures` `(` $failure_propagation_mode^ `)`)?$current `:` custom<SemiFunctionType>(type($current), type($outputs))attr-dict-with-keyword regions`
#[mlir::op(
    "transform.match.structured",
    traits(TransformOpInterface, SingleBlock)
)]
pub struct MatchStructuredOp {
    pub current: ValueId,
    pub failure_propagation_mode: Option<FailurePropagationMode>,
    pub body_region: RegionId,
    pub outputs: Vec<Ty>,
}

impl<'a> IRParse<'a> for MatchStructuredOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.ctx(), "transform.match.structured", false);
        if p.eat_kw("failures") {
            p.expect("(")?;
            let w = p.ident()?;
            let Some(m) = <FailurePropagationMode as crate::Cases>::from_word(w) else { return p.err(format!("invalid failure propagation mode `{w}`")) };
            p.expect(")")?;
            f.attr("failure_propagation_mode", Const::int_attr(p.ctx(), crate::Cases::index(m), Ty::I32));
        }
        let v = p.value(ssa)?;
        f.operand(v);
        p.expect(":")?;
        let (arg, results) = syntax::read_semi(p, true)?;
        p.typed(ssa, v, arg);
        f.results(results);
        let a = p.opt_attributes()?;
        f.attrs(a);
        let r = p.region(ctx, ssa)?;
        p.close_region(ssa, r, "transform.match.structured.yield");
        f.region(r);
        f.finish(ssa, p)
    }
}

impl IRPrint for MatchStructuredOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let s = self.to_op(ctx);
        let mode = self.failure_propagation_mode.map_or_else(String::new, |m| format!(" failures({})", crate::Cases::word(m)));
        let d = syntax::dict::<Self>(p, ctx, &s, &["failure_propagation_mode"], &[], true);
        format!("{mode} {} : {}{d} {}", p.value(self.current), syntax::show_semi(ctx, ssa.value(self.current).ty(), &self.outputs), p.region_eliding(ctx, ssa, self.body_region, true, "transform.match.structured.yield"))
    }
}
