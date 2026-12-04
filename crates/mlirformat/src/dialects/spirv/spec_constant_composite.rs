#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SpecConstantComposite @sym (@a, @b) : !spirv.array<2 x i32>`
#[mlir::op("spirv.SpecConstantComposite", custom, ods("type" = C::Type(None), "sym_name" = C::Str))]
pub struct SpecConstantCompositeOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub constituents: Attribute<'a>,
}

impl crate::common::Print for SpecConstantCompositeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(name), Attribute::Type(ty), Attribute::Array(parts)) = (symbol_text(&self.sym_name), &self.type_, &self.constituents) else { return self.print_generic(p) };
        if !self.attrs.is_empty() || parts.is_empty() {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        write!(p, " ({}) : {ty}", crate::print::Sep(parts, ", "))?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for SpecConstantCompositeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = Attribute::str(&p.sym_name()?);
        p.expect("(")?;
        let parts = p.list(")", Parser::attr)?;
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let op = SpecConstantCompositeOp { type_, sym_name, constituents: Attribute::Array(parts), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
