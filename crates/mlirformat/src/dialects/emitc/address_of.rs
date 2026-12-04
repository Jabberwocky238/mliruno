#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.address_of %v : !emitc.lvalue<t>` (EmitC.td): the result `!emitc.ptr<t>`
#[mlir::op("emitc.address_of", custom, results(result))]
pub struct AddressOfOp<'a> {
    #[slot(reference_ty)]
    pub reference: crate::ValueId,
    pub reference_ty: crate::Type<'a>,
    pub result: crate::Type<'a>,
}

impl Print for AddressOfOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.reference)?;
        write!(p, " : {}", self.reference_ty)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for AddressOfOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let reference = p.value()?;
        p.expect(":")?;
        let reference_ty = p.ty()?;
        let attrs = p.opt_dict()?;
        let crate::Type::Extended(e) = &reference_ty else { return p.err("expected an `!emitc.lvalue`") };
        let (true, Some(inner)) = (e.name == "emitc.lvalue", e.inner()) else { return p.err("expected an `!emitc.lvalue`") };
        let result = match Parser::read(&alloc::format!("!emitc.ptr<{inner}>"), |q| q.ty()) {
            Ok(t) => t.owned(),
            Err(e) => return p.err(alloc::format!("{e:?}")),
        };
        let op = AddressOfOp { reference, reference_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
