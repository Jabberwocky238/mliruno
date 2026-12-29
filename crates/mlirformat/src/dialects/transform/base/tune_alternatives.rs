use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// `transform.tune.alternatives<"name"> [selected_region = (N | %param)] [attributes {..}] [: param 类型] [-> 结果类型] { .. }, { .. }`
///
/// MLIR 的格式里选中的 region 用 `custom<AlternativesOpSelectedRegion>`：整数（记成 `N : index`）或 operand。
/// 各 region 以 `transform.yield` 结尾（隐式终结符，不带 operand 时不写）。
#[mlir::op(
    "transform.tune.alternatives",
    traits(TransformOpInterface, SingleBlock)
)]
pub struct TuneAlternativesOp {
    pub name: Attr,
    pub selected_region_attr: Option<Attr>,
    pub selected_region_param: Option<ValueId>,
    pub alternatives: Vec<RegionId>,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for TuneAlternativesOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.tune.alternatives", false);
        p.expect("<")?;
        let name = p.attr()?;
        f.attr("name", name);
        p.expect(">")?;
        let mut param = None;
        if p.eat_kw("selected_region") {
            p.expect("=")?;
            if p.at(b'%') {
                param = Some(p.value(ssa)?);
            } else {
                let n = syntax::signed(p)?;
                f.attr("selected_region_attr", Body::int_attr(p.interners(), n, Ty::INDEX));
            }
        }
        let a = p.opt_attributes()?;
        f.attrs(a);
        if p.eat(":") {
            let t = p.ty()?;
            match param {
                Some(v) => p.typed(ssa, v, t),
                None => return p.err("unexpected type for a missing selected region param"),
            }
        }
        f.opt_operand(param);
        if p.eat("->") {
            let mut ts = vec![p.ty()?];
            while p.eat(",") {
                ts.push(p.ty()?);
            }
            f.results(ts);
        }
        while p.at(b'{') {
            let r = p.region(ctx, ssa)?;
            p.close_region(ssa, r, "transform.yield");
            f.region(r);
            if !p.eat(",") {
                break;
            }
        }
        f.finish(ssa, p)
    }
}

impl IRPrint for TuneAlternativesOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let mut out = format!("<{}>", Printer::attr_text(itn, self.name));
        match (self.selected_region_param, self.selected_region_attr.and_then(|a| itn.attr_data(a).as_i64())) {
            (Some(v), _) => out.push_str(&format!(" selected_region = {}", p.value(v))),
            (None, Some(n)) => out.push_str(&format!(" selected_region = {n}")),
            (None, None) => {}
        }
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["name", "selected_region_attr"], &[], true));
        if let Some(v) = self.selected_region_param {
            out.push_str(&format!(" : {}", Printer::type_text(itn, ssa.value(v).ty())));
        }
        if !self.results.is_empty() {
            out.push_str(&format!(" -> {}", Printer::types_text(itn, self.results.iter().copied())));
        }
        let regions: Vec<String> = self.alternatives.iter().map(|r| p.region_eliding(ctx, ssa, *r, true, "transform.yield")).collect();
        if !regions.is_empty() {
            out.push(' ');
            out.push_str(&regions.join(", "));
        }
        out
    }
}
