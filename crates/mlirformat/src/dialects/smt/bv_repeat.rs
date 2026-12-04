#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.bv.repeat 3 times %x : !smt.bv<w>` (SMTOps.cpp): the result `!smt.bv<3 w>`, the count
/// its width over the input's
#[mlir::op("smt.bv.repeat", custom, results(result))]
pub struct RepeatOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    pub input_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for RepeatOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(w), Some(r)) = (bv_width(&self.input_ty), bv_width(&self.result)) else { return self.print_generic(p) };
        if w == 0 || r % w != 0 {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {} times ", r / w)?;
        p.value(self.input)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.input_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for RepeatOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.ws();
        let count: u64 = p.number()?;
        if count == 0 {
            return p.err("integer must be positive");
        }
        p.expect_lit("times")?;
        let input = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let input_ty = p.ty()?;
        let Some(w) = bv_width(&input_ty) else { return p.err("input must have bit-vector type") };
        let Some(result) = w.checked_mul(count).filter(|r| *r < 1 << 63).and_then(bv_of) else {
            return p.err("result bit-width (provided integer times bit-width of the input type) must fit into 63 bits");
        };
        let op = RepeatOp { input, input_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
