#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EXT.SpecConstantCompositeReplicate @sym (@a) : !spirv.array<2 x i32>`
#[mlir::op("spirv.EXT.SpecConstantCompositeReplicate", custom, ods("type" = C::Type(None), "sym_name" = C::Str, "constituent" = C::SymbolRef))]
pub struct EXTSpecConstantCompositeReplicateOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub constituent: Attribute<'a>,
}

impl crate::common::Print for EXTSpecConstantCompositeReplicateOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(name), Attribute::Type(ty), true) = (symbol_text(&self.sym_name), &self.type_, self.attrs.is_empty()) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        write!(p, " ({}) : {ty}", self.constituent)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for EXTSpecConstantCompositeReplicateOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = Attribute::str(&p.sym_name()?);
        p.expect("(")?;
        p.ws();
        if !p.at(b'@') {
            return p.err("expected a symbol reference");
        }
        let constituent = p.attr()?;
        p.expect(")")?;
        p.expect(":")?;
        let type_ = Attribute::Type(p.ty()?);
        let op = EXTSpecConstantCompositeReplicateOp { type_, sym_name, constituent, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
