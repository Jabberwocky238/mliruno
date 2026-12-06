use super::*;

use super::super::syntax;

/// MLIR 的格式：`custom<SequenceOpOperands>($root, type($root), $extra_bindings, type($extra_bindings)) (`->` type($results)^)? `failures` `(` $failure_propagation_mode `)` attr-dict-with-keyword regions`
#[mlir::op(
    "transform.sequence",
    default_dialect = "transform",
    results(results),
    traits(AttrSizedOperandSegments, PossibleTopLevelTransformOpTrait, SingleBlock)
)]
pub struct SequenceOp {
    #[attr(int = "i32")]
    pub failure_propagation_mode: FailurePropagationMode,
    #[slot(root_ty)]
    pub root: Option<ValueId>,
    #[slot(extra_bindings_ty)]
    pub extra_bindings: Vec<ValueId>,
    #[region]
    pub body: RegionId,
    pub root_ty: Option<Type<'static>>,
    pub extra_bindings_ty: Vec<Type<'static>>,
    pub results: Vec<Type<'static>>,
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
        f.finish(p)
    }
}

impl IRPrint for SequenceOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state();
        let mut out = String::from(" ");
        if let Some(r) = self.root {
            out.push_str(&p.value(r));
            if self.extra_bindings.is_empty() {
                out.push_str(&format!(" : {}", ssa.value_type(r)));
            } else {
                out.push_str(&format!(", {}", p.values(&self.extra_bindings)));
                let ts = syntax::types_of(ssa, &self.extra_bindings);
                out.push_str(&format!(" : ({}, {})", ssa.value_type(r), crate::join_types(&ts)));
            }
        }
        if !self.results.is_empty() {
            out.push_str(&format!(" -> {}", crate::join_types(&self.results)));
        }
        out.push_str(&format!(" failures({})", crate::Cases::word(self.failure_propagation_mode)));
        out.push_str(&syntax::dict(p, &s, &["failure_propagation_mode"], &[], true));
        out.push(' ');
        out.push_str(&p.region_eliding(ctx, ssa, self.body, true, "transform.yield"));
        out
    }
}
