#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.global exported @g i32 mutable : { .. }` (WasmSSAOps.cpp): the region with its
/// terminator, left out when empty; no attribute dictionary (an op with more is generic)
#[mlir::op("wasmssa.global", custom, traits(AffineScope, AutomaticAllocationScope, ConstantExpressionInitializerOpTrait, IsIsolatedFromAbove), ods("sym_name" = C::Str, "isMutable" = C::Unit, "exported" = C::Unit))]
pub struct GlobalOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[attr(name = "isMutable")]
    pub is_mutable: bool,
    pub exported: bool,
    pub initializer: crate::RegionId,
}

impl crate::common::Print for GlobalOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        use crate::common::Op;
        use core::fmt::Write;
        let (Some(sym), Attribute::Type(t), true) = (str_of(&self.sym_name), &self.type_, self.attrs.is_empty()) else {
            return self.print_generic(p);
        };
        p.op_name(Self::spec().name)?;
        if self.exported {
            p.write_str(" exported")?;
        }
        write!(p, " @{sym} {t}")?;
        if self.is_mutable {
            p.write_str(" mutable")?;
        }
        p.write_str(" :")?;
        if !p.region_empty(self.initializer) {
            p.write_char(' ')?;
            p.region(self.initializer, false)?;
        }
        Ok(())
    }
}

impl crate::common::Parse for GlobalOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        use crate::common::Op;
        let exported = p.eat_kw("exported");
        let sym_name = Attribute::Str { lit: p.sym_name()?.into(), ty: None };
        let type_ = Attribute::Type(p.ty()?);
        let is_mutable = p.eat_kw("mutable");
        p.expect(":")?;
        p.ws();
        let initializer = if p.at(b'{') { p.region()? } else { p.empty_region() };
        let op = GlobalOp { sym_name, type_, is_mutable, exported, initializer, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
