use super::*;

use mlircontext::{Attr, AttrData};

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
    pub matchers: Attr,
    pub actions: Attr,
    pub updated: Ty,
    pub forwarded_outputs: Vec<Ty>,
}

impl<'a> IRParse<'a> for ForeachMatchOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.foreach_match", false);
        loop {
            if p.eat_kw("restrict_root") {
                f.attr("restrict_root", Attr::UNIT);
            } else if p.eat_kw("flatten_results") {
                f.attr("flatten_results", Attr::UNIT);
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
            matchers.push(symbol(p)?);
            p.expect("->")?;
            actions.push(symbol(p)?);
            if !p.eat(",") {
                break;
            }
        }
        f.attr("matchers", p.interners().attr(AttrData::Array(matchers.into())));
        f.attr("actions", p.interners().attr(AttrData::Array(actions.into())));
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
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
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
        let (Some(ms), Some(acts)) = (Body::array(itn, self.matchers), Body::array(itn, self.actions)) else { return out };
        let pairs: Vec<String> = ms.iter().zip(acts).map(|(&m, &a)| format!("{}{} -> {}", p.newline(4), Printer::attr_text(itn, m), Printer::attr_text(itn, a))).collect();
        out.push_str(&pairs.join(", "));
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["matchers", "actions", "restrict_root", "flatten_results"], &[], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

impl ForeachMatchOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}

/// 一个符号 `@name`
fn symbol(p: &mut Cursor<'_, '_>) -> Result<Attr, ParseError> {
    p.ws();
    let name = p.symbol_name()?;
    let itn = p.interners();
    Ok(itn.attr(AttrData::SymbolRef(Box::from([itn.sym(&name)]))))
}

/// MLIR 的 `ForeachMatchOp::getAsmResultNames`
fn foreach_names(op: &ForeachMatchOp, _ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
    let mut v = vec![Some(String::from("updated_root"))];
    v.extend(op.forwarded_outputs.iter().map(|_| Some(String::from("yielded"))));
    v
}
