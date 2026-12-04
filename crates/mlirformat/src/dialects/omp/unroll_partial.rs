#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.unroll_partial(%cli) {unroll_factor = 4 : i64}` (OpenMPDialect.cpp): the factor among the
/// attributes
#[mlir::op("omp.unroll_partial", custom, ods("unroll_factor" = C::Int { width: 64, sign: Sign::Signless, min: Some(1), cases: None }))]
pub struct UnrollPartialOp<'a> {
    #[slot(applyee_ty)]
    pub applyee: ValueId,
    #[attr(int = "i64")]
    pub unroll_factor: Attribute<'a>,
    #[dtype(is = "!omp.cli")]
    pub applyee_ty: Type<'a>,
}

impl crate::common::Print for UnrollPartialOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.applyee)?;
        p.write_char(')')?;
        let mut all = alloc::vec![crate::common::NamedAttr::of("unroll_factor", self.unroll_factor.clone())];
        all.extend(self.attrs.iter().cloned());
        all.sort_by(|a, b| a.name.cmp(&b.name));
        p.attr_dict("", &all, &[])
    }
}

impl crate::common::Parse for UnrollPartialOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let applyee = p.value()?;
        p.expect(")")?;
        let mut attrs = p.opt_dict()?;
        let Some(at) = attrs.iter().position(|a| a.name == "unroll_factor") else { return p.err("expected `unroll_factor`") };
        let Some(unroll_factor) = attrs.remove(at).value else { return p.err("`unroll_factor` takes a value") };
        let applyee_ty = Type::try_from("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let op = UnrollPartialOp { applyee, unroll_factor, applyee_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
