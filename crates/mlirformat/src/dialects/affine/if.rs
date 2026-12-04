#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("affine.if", custom, results(results), traits(ConditionallySpeculatable, HasRecursiveMemoryEffects, NoRegionArguments, RecursivelySpeculatableImplTrait, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::affine::AffineYieldOp))]
pub struct If<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub condition: Attribute<'a>,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[dtype(is = index)]
    pub args_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for If<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let body = {
            let alias = |n: &str| p.alias(n).map(String::from);
            body_of(&self.condition, "affine_set", &alias)
        };
        let shaped = body
            .as_deref()
            .and_then(|b| Set::try_from(b).ok())
            .filter(|s| s.dims.len() + s.syms.as_ref().map_or(0, Vec::len) == self.args.len());
        let Some(set) = shaped else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        write_call(p, &self.condition, &self.args, set.dims.len())?;
        match &*self.results {
            [] => {}
            [t] => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        p.write_char(' ')?;
        p.region_body(self.then_region, "affine.yield")?;
        if !p.region_empty(self.else_region) {
            p.write_str(" else ")?;
            p.region_body(self.else_region, "affine.yield")?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for If<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.attr()?;
        let args = read_call(p)?;
        let results = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let then_region = p.region()?;
        p.close_region(then_region, "affine.yield");
        let else_region = match p.eat_kw("else") {
            true => {
                let r = p.region()?;
                p.close_region(r, "affine.yield");
                r
            }
            false => p.empty_region(),
        };
        let op = If {
            args,
            condition,
            then_region,
            else_region,
            args_ty: Type::Index,
            results,
            attrs: p.opt_dict()?,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}
