#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.int.constant -123` (SMTOps.cpp): the value an APInt of the width MLIR's parser reads it
/// in (four bits a decimal digit), unsigned (`3973 : ui12`), written signed
#[mlir::op("smt.int.constant", custom, results(result))]
pub struct IntConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!smt.int")]
    pub result: Type<'a>,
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
