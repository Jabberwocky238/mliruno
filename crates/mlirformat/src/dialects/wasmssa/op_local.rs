#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.local of type i32` (WasmSSAOps.td): the result `!wasmssa<local ref to i32>`
#[mlir::op("wasmssa.local", custom, results(result))]
pub struct LocalOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub result: Type<'a>,
}

impl crate::common::Print for LocalOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        use crate::common::Op;
        use core::fmt::Write;
        let Attribute::Type(t) = &self.type_ else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " of type {t}")?;
        p.attr_dict("", &self.attrs, &[])
    }
}

impl crate::common::Parse for LocalOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        use crate::common::Op;
        p.expect_lit("of")?;
        p.expect_lit("type")?;
        let t = p.ty()?;
        let attrs = p.opt_dict()?;
        let result = match Parser::read(&format!("!wasmssa<local ref to {t}>"), |q| q.ty()) {
            Ok(r) => r.owned(),
            Err(e) => return p.err(format!("{e:?}")),
        };
        let op = LocalOp { type_: Attribute::Type(t), result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
