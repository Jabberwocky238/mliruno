#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from memref_ops.rs ----

/// `memref.alloca_scope -> (types) { .. } {attrs}` (MemRefOps.cpp): the terminator left out
/// where nothing is returned
#[mlir::op("memref.alloca_scope", custom, results(results), traits(AutomaticAllocationScope, HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::memref::AllocaScopeReturnOp))]
pub struct AllocaScopeOp<'a> {
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub results: Vec<Type<'a>>,
}

impl Print for AllocaScopeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        if !self.results.is_empty() {
            write!(p, " -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body(self.body_region, "memref.alloca_scope.return")?;
        } else {
            p.region(self.body_region, false)?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for AllocaScopeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let body_region = p.region()?;
        p.close_region(body_region, "memref.alloca_scope.return");
        let op = AllocaScopeOp { body_region, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
