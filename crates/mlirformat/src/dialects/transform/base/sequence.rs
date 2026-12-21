use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`custom<SequenceOpOperands>($root, type($root), $extra_bindings, type($extra_bindings)) (`->` type($results)^)? `failures` `(` $failure_propagation_mode `)` attr-dict-with-keyword regions`
#[mlir::op(
    "transform.sequence",
    default_dialect = "transform",
    traits(TransformOpInterface, AttrSizedOperandSegments, PossibleTopLevelTransformOpTrait, SingleBlock, Sequence(body))
)]
pub struct SequenceOp {
    pub failure_propagation_mode: FailurePropagationMode,
    pub root: Option<ValueId>,
    pub extra_bindings: Vec<ValueId>,
    pub body: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for SequenceOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.sequence", true);
        let (mut root, mut extras) = (None, Vec::new());
        if p.at(b'%') {
            let r = p.value(ssa)?;
            root = Some(r);
            if p.eat(",") {
                extras = p.values(ssa)?;
            }
            p.expect(":")?;
            let paren = p.eat("(");
            let rt = p.ty()?;
            p.typed(ssa, r, rt);
            if !extras.is_empty() {
                for v in &extras {
                    p.expect(",")?;
                    let t = p.ty()?;
                    p.typed(ssa, *v, t);
                }
            }
            if paren {
                p.expect(")")?;
            }
        }
        if p.eat("->") {
            let mut ts = vec![p.ty()?];
            while p.eat(",") {
                ts.push(p.ty()?);
            }
            f.results(ts);
        }
        if !p.eat_kw("failures") {
            return p.err("expected `failures`");
        }
        p.expect("(")?;
        let w = p.ident()?;
        let Some(m) = <FailurePropagationMode as crate::Cases>::from_word(w) else { return p.err(format!("invalid failure propagation mode `{w}`")) };
        p.expect(")")?;
        f.attr("failure_propagation_mode", syntax::int(32, crate::Cases::index(m)));
        let a = p.opt_attributes()?;
        f.attrs(a);
        let r = p.region(ctx, ssa)?;
        p.close_region(ssa, r, "transform.yield");
        f.region(r);
        f.opt_operand(root);
        f.operands(&extras);
        f.finish(ssa, p)
    }
}

impl IRPrint for SequenceOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let mut out = String::from(" ");
        if let Some(r) = self.root {
            out.push_str(&p.value(r));
            if self.extra_bindings.is_empty() {
                out.push_str(&format!(" : {}", ssa.value(r).ty()));
            } else {
                out.push_str(&format!(", {}", p.values(&self.extra_bindings)));
                let ts = syntax::types_of(ssa, &self.extra_bindings);
                out.push_str(&format!(" : ({}, {})", ssa.value(r).ty(), mlircontext::Type::join(&ts)));
            }
        }
        if !self.results.is_empty() {
            out.push_str(&format!(" -> {}", mlircontext::Type::join(&self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>())));
        }
        out.push_str(&format!(" failures({})", crate::Cases::word(self.failure_propagation_mode)));
        out.push_str(&syntax::dict(p, ssa.interners(), &s, &["failure_propagation_mode"], &[], true));
        out.push(' ');
        out.push_str(&p.region_eliding(ctx, ssa, self.body, true, "transform.yield"));
        out
    }
}
