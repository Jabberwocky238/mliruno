//! The smt ops of a custom form of MLIR's C++

use crate::common::{Attribute, Op, Parse, Print, Str, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::Printer;
use crate::ValueId;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::{self, Write};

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

/// `smt.int.constant -123` (SMTOps.cpp): the value an APInt of the width MLIR's parser reads it
/// in (four bits a decimal digit), unsigned (`3973 : ui12`), written signed
#[mlir::op("smt.int.constant", custom, results(result))]
pub struct IntConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
}

/// An unsigned integer of `width` bits in decimal digits, from the little-endian 32-bit limbs
/// `limbs` (no `u128` holds 84 bits' worth of sign)
fn limbs_text(limbs: &[u32]) -> String {
    let mut limbs = limbs.to_vec();
    let mut digits = Vec::new();
    while limbs.iter().any(|&l| l != 0) {
        let mut rem = 0u64;
        for l in limbs.iter_mut().rev() {
            let cur = (rem << 32) | u64::from(*l);
            *l = (cur / 10) as u32;
            rem = cur % 10;
        }
        digits.push(b'0' + rem as u8);
    }
    if digits.is_empty() {
        digits.push(b'0');
    }
    digits.reverse();
    String::from_utf8(digits).unwrap_or_default()
}

/// Decimal `text` as little-endian limbs of `width` bits
fn text_limbs(text: &str, width: u32) -> Option<Vec<u32>> {
    let mut limbs = alloc::vec![0u32; width.div_ceil(32) as usize];
    for c in text.bytes() {
        let d = u64::from(c.checked_sub(b'0').filter(|d| *d < 10)?);
        let mut carry = d;
        for l in limbs.iter_mut() {
            let cur = u64::from(*l) * 10 + carry;
            *l = cur as u32;
            carry = cur >> 32;
        }
    }
    Some(limbs)
}

/// `limbs` of `width` bits negated (two's complement)
fn negate(limbs: &mut [u32], width: u32) {
    let mut carry = 1u64;
    for l in limbs.iter_mut() {
        let cur = u64::from(!*l) + carry;
        *l = cur as u32;
        carry = cur >> 32;
    }
    mask(limbs, width);
}

fn mask(limbs: &mut [u32], width: u32) {
    let rem = width % 32;
    if rem != 0
        && let Some(top) = limbs.last_mut()
    {
        *top &= (1u32 << rem) - 1;
    }
}

fn top_bit(limbs: &[u32], width: u32) -> bool {
    let b = width - 1;
    limbs.get((b / 32) as usize).is_some_and(|l| l >> (b % 32) & 1 == 1)
}

impl Print for IntConstantOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Attribute::Int { lit, ty: Some(Type::Integer { width, .. }) } = &self.value else { return self.print_generic(p) };
        let (lit, width) = (lit.as_ref(), *width);
        let Some(mut limbs) = text_limbs(lit.trim_start_matches('-'), width).filter(|_| width > 0 && !lit.starts_with('-')) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        // (MLIR writes the APInt signed)
        if top_bit(&limbs, width) {
            negate(&mut limbs, width);
            p.write_char('-')?;
        }
        p.write_str(&limbs_text(&limbs))?;
        p.attr_dict("", &self.attrs, &["value"])?;
        p.loc(&self.loc)
    }
}

impl Parse for IntConstantOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.ws();
        let negative = p.eat("-");
        p.ws();
        let rest = p.rest();
        let n = rest.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            return p.err("expected integer value");
        }
        let text = &rest[..n];
        p.seek(p.pos() + n);
        // `StringRef::getAsInteger`: four bits a digit after the leading zeros, 64 for zero
        let digits = text.trim_start_matches('0');
        let mut width = if digits.is_empty() { 64 } else { 4 * digits.len() as u32 };
        let mut limbs = text_limbs(digits, width).unwrap_or_default();
        if top_bit(&limbs, width) {
            width += 1;
            limbs.resize(width.div_ceil(32) as usize, 0);
        }
        if negative {
            negate(&mut limbs, width);
        }
        let value = Attribute::Int { lit: Str::Owned(limbs_text(&limbs)), ty: Some(Type::Integer { signedness: crate::common::Signedness::Unsigned, width }) };
        let attrs = p.opt_dict()?;
        let result = Type::try_from("!smt.int").or_else(|e| p.err(e.msg))?.owned();
        let op = IntConstantOp { value, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_negative_constant_is_its_twos_complement() {
        let mut l = text_limbs("123", 12).unwrap();
        negate(&mut l, 12);
        assert_eq!(limbs_text(&l), "3973");
        assert!(top_bit(&l, 12));
        assert_eq!(limbs_text(&text_limbs("184467440737095516152", 84).unwrap()), "184467440737095516152");
    }
}

/// The width of `!smt.bv<w>`
fn bv_width(t: &Type<'_>) -> Option<u64> {
    let Type::Extended(e) = t else { return None };
    if e.name != "smt.bv" {
        return None;
    }
    e.inner()?.trim().parse().ok()
}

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

/// `!smt.bv<w>`
fn bv_of<'a>(w: u64) -> Option<Type<'a>> {
    Parser::read(&alloc::format!("!smt.bv<{w}>"), |q| q.ty()).ok().map(|t| t.owned())
}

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
