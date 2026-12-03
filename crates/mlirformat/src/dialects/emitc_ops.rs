//! The emitc ops of a custom form of MLIR's C++ (`EmitC.cpp`)

use crate::common::{Attribute, Op, Parse, Print};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::Printer;
use core::fmt::{self, Write};

/// `emitc.include <"header.h">` (standard) or `emitc.include "header.h"`
#[mlir::op("emitc.include", custom)]
pub struct IncludeOp<'a> {
    pub include: Attribute<'a>,
    pub is_standard_include: bool,
}

impl Print for IncludeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Attribute::Str { lit, .. } = &self.include else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        if self.is_standard_include {
            write!(p, " <\"{lit}\">")
        } else {
            write!(p, " \"{lit}\"")
        }
    }
}

impl Parse for IncludeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let is_standard_include = p.eat("<");
        p.ws();
        if !p.at(b'"') {
            return p.err("expected string attribute");
        }
        let include = Attribute::Str { lit: p.string()?.into(), ty: None };
        if is_standard_include && !p.eat(">") {
            return p.err("expected trailing '>' for standard include");
        }
        let op = IncludeOp { include, is_standard_include, attrs: alloc::vec::Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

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
        p.attr_dict("", &self.attrs, &[])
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

/// `emitc.if %c { .. } else { .. } {attrs}` (EmitC.cpp): the `emitc.yield`s left out, the else
/// region where it has a block
#[mlir::op("emitc.if", custom)]
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: crate::ValueId,
    #[region(name = "thenRegion")]
    pub then_region: crate::RegionId,
    #[region(name = "elseRegion")]
    pub else_region: crate::RegionId,
    #[dtype(is = i1)]
    pub condition_ty: crate::Type<'a>,
}

impl Print for IfOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.condition)?;
        p.write_char(' ')?;
        p.region_body(self.then_region, "emitc.yield")?;
        if !p.region_empty(self.else_region) {
            p.write_str(" else ")?;
            p.region_body(self.else_region, "emitc.yield")?;
        }
        p.attr_dict("", &self.attrs, &[])
    }
}

impl Parse for IfOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.value()?;
        let then_region = p.region()?;
        p.close_region(then_region, "emitc.yield");
        let else_region = if p.eat_kw("else") {
            let r = p.region()?;
            p.close_region(r, "emitc.yield");
            r
        } else {
            p.empty_region()
        };
        let attrs = p.opt_dict()?;
        let op = IfOp { condition, then_region, else_region, condition_ty: crate::Type::I1, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
