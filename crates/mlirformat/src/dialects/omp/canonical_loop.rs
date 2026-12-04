#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.canonical_loop(%cli) %iv : i32 in range(%n) { .. }` (OpenMPDialect.cpp): the induction
/// variable the entry block's argument, the terminators written
#[mlir::op("omp.canonical_loop", custom)]
pub struct CanonicalLoopOp<'a> {
    #[slot(trip_count_ty, name = "tripCount")]
    pub trip_count: ValueId,
    #[slot(cli_ty)]
    pub cli: Vec<ValueId>,
    pub region: RegionId,
    pub trip_count_ty: Type<'a>,
    #[dtype(is = "!omp.cli")]
    pub cli_ty: Type<'a>,
}

impl crate::common::Print for CanonicalLoopOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let args = p.entry_args(self.region);
        let Some([iv]) = args.as_deref() else { return self.print_generic(p) };
        let iv = iv.value;
        p.op_name(Self::spec().name)?;
        if let Some(c) = self.cli.first() {
            p.write_char('(')?;
            p.value(*c)?;
            p.write_char(')')?;
        }
        p.write_char(' ')?;
        p.value(iv)?;
        write!(p, " : {} in range(", self.trip_count_ty)?;
        p.value(self.trip_count)?;
        p.write_str(") ")?;
        p.region(self.region, false)?;
        p.attr_dict("", &self.attrs, &[])
    }
}

impl crate::common::Parse for CanonicalLoopOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let mut cli = Vec::new();
        if p.eat("(") {
            cli.push(p.value()?);
            p.expect(")")?;
        }
        let iv = String::from(p.sigil('%')?);
        p.expect(":")?;
        let trip_count_ty = p.ty()?;
        p.expect_lit("in")?;
        p.expect_lit("range")?;
        p.expect("(")?;
        let trip_count = p.value()?;
        p.expect(")")?;
        let region = p.region()?;
        let arg = p.new_arg(iv, trip_count_ty.clone(), None);
        p.set_entry_args(region, vec![arg]);
        let attrs = p.opt_dict()?;
        let cli_ty = Type::try_from("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let op = CanonicalLoopOp { trip_count, cli, region, trip_count_ty, cli_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
