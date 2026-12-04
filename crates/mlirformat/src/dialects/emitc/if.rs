#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.if %c { .. } else { .. } {attrs}` (EmitC.cpp): the `emitc.yield`s left out, the else
/// region where it has a block
#[mlir::op("emitc.if", custom, traits(HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::emitc::YieldOp), kinds(operands = [K::Integer]))]
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: crate::ValueId,
    #[region(name = "thenRegion")]
    pub then_region: crate::RegionId,
    #[region(name = "elseRegion")]
    pub else_region: crate::RegionId,
    #[dtype(is = i1)]
    pub condition_ty: crate::Type<'a>,
}

impl Print for IfOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.condition)?;
        p.write_char(' ')?;
        p.region_body(self.then_region, "emitc.yield")?;
        if !p.region_empty(self.else_region) {
            p.write_str(" else ")?;
            p.region_body(self.else_region, "emitc.yield")?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for IfOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.value()?;
        let then_region = p.region()?;
        p.close_region(then_region, "emitc.yield");
        let else_region = if p.eat_kw("else") {
            let r = p.region()?;
            p.close_region(r, "emitc.yield");
            r
        } else {
            p.empty_region()
        };
        let attrs = p.opt_dict()?;
        let op = IfOp { condition, then_region, else_region, condition_ty: crate::Type::I1, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
