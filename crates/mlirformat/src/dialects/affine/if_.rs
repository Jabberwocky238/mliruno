use super::*;

use mlircontext::Attr;

use crate::AffineSet;

/// `affine.if #set(%d, ..)[%s, ..] [-> t] { .. } [else { .. }] {attrs}`：没有结果时省略隐式的 `affine.yield`
#[mlir::op(
    "affine.if",
    traits(HasRecursiveMemoryEffects, NoRegionArguments, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator)
)]
pub struct IfOp {
    #[dtype(is = index)]
    pub operands: Vec<ValueId>,
    pub condition: Attr,
    #[name = "thenRegion"]
    pub then_region: RegionId,
    #[name = "elseRegion"]
    pub else_region: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for IfOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = IfOp ::default();
        op.condition = p.attr()?;
        let Some(set) = AffineSet::of(op.condition, p.interners()) else { return p.err("affine.if: expected an integer set") };
        let dims;
        (op.operands, dims) = read_call(p, ssa)?;
        if set.dims as usize != dims || (set.dims + set.syms) as usize != op.operands.len() {
            return p.err("affine.if: operand count and integer set dim / symbol count must match");
        }
        if p.eat("->") {
            op.results = p.arrow_types()?;
        }
        op.then_region = p.region(ctx, ssa)?;
        p.close_region(ssa, op.then_region, "affine.yield");
        if p.eat_kw("else") {
            op.else_region = p.region(ctx, ssa)?;
            p.close_region(ssa, op.else_region, "affine.yield");
        } else {
            op.else_region = p.empty_region(ssa);
        }
        op.attrs = p.opt_dict()?;
        Ok(op)
    }
}

impl IRPrint for IfOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let dims = AffineSet::of(self.condition, itn).map_or(0, |s| s.dims as usize);
        let mut out = format!(" {}{}{} ", Printer::attr_text(itn, self.condition), show_call(p, &self.operands, dims), show_arrow(itn, &self.results));
        let region = |r| if self.results.is_empty() { p.region_eliding(ctx, ssa, r, false, "affine.yield") } else { p.region(ctx, ssa, r, false) };
        out.push_str(&region(self.then_region));
        if !ssa.region(self.else_region).blocks().is_empty() {
            out.push_str(" else ");
            out.push_str(&region(self.else_region));
        }
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out
    }
}
