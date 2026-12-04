#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("scf.index_switch", custom, results(results), traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp), ods("cases" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }), kinds(operands = [K::Index]))]
pub struct IndexSwitch<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: crate::common::Attribute<'a>,
    #[region(name = "defaultRegion")]
    pub default_region: RegionId,
    #[region(name = "caseRegions")]
    pub case_regions: Vec<RegionId>,
    #[dtype(is = index)]
    pub arg_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl Print for IndexSwitch<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let values = self.cases.dense_values().unwrap_or_default();
        let one = |r: RegionId| plain(p, r, 1) && !p.region_empty(r);
        if values.len() != self.case_regions.len() || !self.case_regions.iter().all(|r| one(*r)) || !one(self.default_region) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.arg)?;
        p.attr_dict("", &self.attrs, &[])?;
        if !self.results.is_empty() {
            write!(p, " -> {}", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        for (v, r) in values.iter().zip(&self.case_regions) {
            p.nl()?;
            write!(p, "case {v} ")?;
            p.region(*r, false)?;
        }
        p.nl()?;
        p.write_str("default ")?;
        p.region_body(self.default_region, "scf.yield")?;
        p.loc(&self.loc)
    }
}

impl Parse for IndexSwitch<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let arg = p.value()?;
        let attrs = p.opt_dict()?;
        let results = match p.eat("->") {
            true => {
                let mut tys = alloc::vec![p.ty()?];
                while p.eat(",") {
                    tys.push(p.ty()?);
                }
                tys
            }
            false => Vec::new(),
        };
        let (mut values, mut case_regions) = (Vec::new(), Vec::new());
        while p.eat_kw("case") {
            let negative = p.eat("-");
            let v: i64 = p.number()?;
            values.push(if negative { -v } else { v });
            let r = p.region()?;
            p.close_region(r, "scf.yield");
            case_regions.push(r);
        }
        p.expect_lit("default")?;
        let default_region = p.region()?;
        p.close_region(default_region, "scf.yield");
        let op = IndexSwitch { arg, cases: crate::common::Attribute::dense_i64(&values), default_region, case_regions, arg_ty: Type::Index, results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
