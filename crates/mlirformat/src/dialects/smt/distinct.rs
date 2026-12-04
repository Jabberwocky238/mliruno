#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.distinct %a, %b : t`, as `smt.eq`
#[mlir::op("smt.distinct", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands), effects())]
pub struct DistinctOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

impl Print for DistinctOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.values(&self.inputs, ", ")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.inputs_ty.first().ok_or(fmt::Error)?)?;
        p.loc(&self.loc)
    }
}

impl Parse for DistinctOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let inputs = p.values()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let inputs_ty = alloc::vec![ty; inputs.len()];
        let op = DistinctOp { inputs, inputs_ty, result: Type::try_from("!smt.bool").or_else(|e| p.err(e.msg))?, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
