#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from shape_ops.rs ----

/// `shape.assuming %w -> (types) { .. } {attrs}`: the terminator left out where nothing is yielded
#[mlir::op("shape.assuming", custom, results(results), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::shape::AssumingYieldOp))]
pub struct AssumingOp<'a> {
    #[slot(witness_ty)]
    pub witness: ValueId,
    #[region(name = "doRegion")]
    pub do_region: RegionId,
    #[dtype(is = "!shape.witness")]
    pub witness_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for AssumingOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.witness)?;
        if !self.results.is_empty() {
            write!(p, " -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body(self.do_region, "shape.assuming_yield")?;
        } else {
            p.region(self.do_region, false)?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for AssumingOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let witness = p.value()?;
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let do_region = p.region()?;
        p.close_region(do_region, "shape.assuming_yield");
        let witness_ty = Type::try_from("!shape.witness").or_else(|e| p.err(e.msg))?;
        let op = AssumingOp { witness, do_region, witness_ty, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
