#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.unroll_heuristic(%cli)` (OpenMPDialect.cpp): `-> ()` after it read and left out
#[mlir::op("omp.unroll_heuristic", custom)]
pub struct UnrollHeuristicOp<'a> {
    #[slot(applyee_ty)]
    pub applyee: ValueId,
    #[dtype(is = "!omp.cli")]
    pub applyee_ty: Type<'a>,
}

impl crate::common::Print for UnrollHeuristicOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.applyee)?;
        p.write_char(')')?;
        p.attr_dict("", &self.attrs, &[])
    }
}

impl crate::common::Parse for UnrollHeuristicOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let applyee = p.value()?;
        p.expect(")")?;
        if p.eat("->") {
            p.expect("(")?;
            p.expect(")")?;
        }
        let attrs = p.opt_dict()?;
        let applyee_ty = Type::try_from("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let op = UnrollHeuristicOp { applyee, applyee_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
