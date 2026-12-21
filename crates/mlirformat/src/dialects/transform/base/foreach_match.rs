use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`oilist( `restrict_root` $restrict_root | `flatten_results` $flatten_results ) `in` $root (`,` $forwarded_inputs^)? custom<ForeachMatchSymbols>($matchers, $actions) attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.foreach_match",
    asm_names = foreach_names,
    traits(TransformOpInterface, TransformHandleTypeInterface(root), TransformHandleTypeInterface(updated), ForeachMatch(matchers, actions))
)]
pub struct ForeachMatchOp {
    pub root: ValueId,
    pub forwarded_inputs: Vec<ValueId>,
    pub restrict_root: bool,
    pub flatten_results: bool,
    pub matchers: Attribute<'static>,
    pub actions: Attribute<'static>,
    pub updated: Ty,
    pub forwarded_outputs: Vec<Ty>,
}

impl<'a> IRParse<'a> for ForeachMatchOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.foreach_match", false);
        loop {
            if p.eat_kw("restrict_root") {
                f.attr("restrict_root", Attribute::Unit);
            } else if p.eat_kw("flatten_results") {
                f.attr("flatten_results", Attribute::Unit);
            } else {
                break;
            }
        }
        if !p.eat_kw("in") {
            return p.err("expected `in`");
        }
        let root = p.value(ssa)?;
        let mut inputs = Vec::new();
        while p.eat(",") {
            inputs.push(p.value(ssa)?);
        }
        let (mut matchers, mut actions) = (Vec::new(), Vec::new());
        loop {
            p.ws();
            matchers.push(Attribute::SymbolRef(vec![p.symbol()?.into()]));
            p.expect("->")?;
            p.ws();
            actions.push(Attribute::SymbolRef(vec![p.symbol()?.into()]));
            if !p.eat(",") {
                break;
            }
        }
        f.attr("matchers", Attribute::Array(matchers));
        f.attr("actions", Attribute::Array(actions));
        f.operand(root);
        f.operands(&inputs);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for ForeachMatchOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let mut out = String::new();
        if self.restrict_root {
            out.push_str(" restrict_root");
        }
        if self.flatten_results {
            out.push_str(" flatten_results");
        }
        out.push_str(&format!(" in {}", p.value(self.root)));
        for v in &self.forwarded_inputs {
            out.push_str(&format!(", {}", p.value(*v)));
        }
        out.push(' ');
        let (Attribute::Array(ms), Attribute::Array(acts)) = (&self.matchers, &self.actions) else { return out };
        let pairs: Vec<String> = ms.iter().zip(acts).map(|(m, a)| format!("{}{m} -> {a}", p.newline(4))).collect();
        out.push_str(&pairs.join(", "));
        out.push_str(&syntax::dict(p, ssa.interners(), &s, &["matchers", "actions", "restrict_root", "flatten_results"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

impl ForeachMatchOp {
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}

/// MLIR 的 `ForeachMatchOp::getAsmResultNames`
fn foreach_names(op: &ForeachMatchOp, _ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
    let mut v = vec![Some(String::from("updated_root"))];
    v.extend(op.forwarded_outputs.iter().map(|_| Some(String::from("yielded"))));
    v
}
