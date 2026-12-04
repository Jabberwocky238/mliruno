#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("scf.execute_region", custom, results(result), traits(HasRecursiveMemoryEffects), ods("no_inline" = C::Unit))]
pub struct ExecuteRegion<'a> {
    pub no_inline: bool,
    pub region: RegionId,
    pub result: Vec<Type<'a>>,
}

impl Print for ExecuteRegion<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        match self.result.as_slice() {
            [] => {}
            [one] if !matches!(one, Type::Function(_)) => write!(p, " -> {one}")?,
            many => write!(p, " -> ({})", Sep(many, ", "))?,
        }
        p.write_char(' ')?;
        if self.no_inline {
            p.write_str("no_inline ")?;
        }
        p.region(self.region, false)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for ExecuteRegion<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let result = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let no_inline = p.eat_kw("no_inline");
        let region = p.region()?;
        let op = ExecuteRegion { no_inline, region, result, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
