#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from smt_ops.rs ----

/// `smt.eq %a, %b : t` (SMTOps.cpp `parseSameOperandTypeVariadicToBoolOp`): the operands' one
/// type once
#[mlir::op("smt.eq", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, SameTypeOperands), effects())]
pub struct EqOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub inputs_ty: Vec<Type<'a>>,
    #[dtype(is = "!smt.bool")]
    pub result: Type<'a>,
}

impl Print for EqOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.values(&self.inputs, ", ")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.inputs_ty.first().ok_or(fmt::Error)?)?;
        p.loc(&self.loc)
    }
}

impl Parse for EqOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let inputs = p.values()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let inputs_ty = alloc::vec![ty; inputs.len()];
        let op = EqOp { inputs, inputs_ty, result: Type::try_from("!smt.bool").or_else(|e| p.err(e.msg))?, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
