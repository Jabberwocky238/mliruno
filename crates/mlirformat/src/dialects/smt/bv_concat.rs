#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.concat %a, %b : !smt.bv<m>, !smt.bv<n>` (SMTOps.cpp): the result `!smt.bv<m + n>`
#[mlir::op("smt.bv.concat", custom, results(result))]
pub struct ConcatOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for ConcatOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.lhs)?;
        p.write_str(", ")?;
        p.value(self.rhs)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}, {}", self.lhs_ty, self.rhs_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for ConcatOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let lhs = p.value()?;
        p.expect(",")?;
        let rhs = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let lhs_ty = p.ty()?;
        p.expect(",")?;
        let rhs_ty = p.ty()?;
        let (Some(m), Some(n)) = (bv_width(&lhs_ty), bv_width(&rhs_ty)) else { return p.err("expected two `!smt.bv` types") };
        let result = match Parser::read(&alloc::format!("!smt.bv<{}>", m + n), |q| q.ty()) {
            Ok(t) => t.owned(),
            Err(e) => return p.err(alloc::format!("{e:?}")),
        };
        let op = ConcatOp { lhs, rhs, lhs_ty, rhs_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
