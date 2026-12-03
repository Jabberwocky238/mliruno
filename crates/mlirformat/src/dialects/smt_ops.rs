//! The smt ops of a custom form of MLIR's C++

use crate::common::{Op, Parse, Print, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::Printer;
use crate::ValueId;
use alloc::vec::Vec;
use core::fmt::{self, Write};

/// `smt.eq %a, %b : t` (SMTOps.cpp `parseSameOperandTypeVariadicToBoolOp`): the operands' one
/// type once
#[mlir::op("smt.eq", custom, results(result))]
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
        write!(p, " : {}", self.inputs_ty.first().ok_or(fmt::Error)?)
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

/// `smt.distinct %a, %b : t`, as `smt.eq`
#[mlir::op("smt.distinct", custom, results(result))]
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
        write!(p, " : {}", self.inputs_ty.first().ok_or(fmt::Error)?)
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
