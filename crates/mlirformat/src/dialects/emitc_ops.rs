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

/// `emitc.expression %a, %b noinline : (t, u) -> r { .. }` (EmitC.cpp): when the operands are
/// distinct, the region's arguments take their names and its entry block is written without them
#[mlir::op("emitc.expression", custom, results(result))]
pub struct ExpressionOp<'a> {
    #[slot(defs_ty)]
    pub defs: alloc::vec::Vec<crate::ValueId>,
    pub do_not_inline: bool,
    pub region: crate::RegionId,
    pub defs_ty: alloc::vec::Vec<crate::Type<'a>>,
    pub result: crate::Type<'a>,
}

impl Print for ExpressionOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if !self.defs.is_empty() {
            p.write_char(' ')?;
            p.values(&self.defs, ", ")?;
        }
        if self.do_not_inline {
            p.write_str(" noinline")?;
        }
        let ty = crate::common::FunctionType { inputs: self.defs_ty.clone(), results: alloc::vec![self.result.clone()] };
        write!(p, " : {ty} ")?;
        let distinct = self.defs.iter().enumerate().all(|(i, v)| !self.defs[..i].contains(v));
        if distinct { p.region_shadowing(self.region, &self.defs) } else { p.region(self.region, true) }
    }
}

impl Parse for ExpressionOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (mut names, mut defs) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
        p.ws();
        while p.at(b'%') {
            let at = p.pos();
            defs.push(p.value()?);
            names.push(p.since(at));
            if !p.eat(",") {
                break;
            }
        }
        let do_not_inline = p.eat_kw("noinline");
        p.expect(":")?;
        let ty = p.fn_ty()?;
        if ty.inputs.len() != defs.len() {
            return p.err(alloc::format!("{} operands present, but expected {}", defs.len(), ty.inputs.len()));
        }
        let Ok([result]) = <[crate::Type<'_>; 1]>::try_from(ty.results) else { return p.err("expected single return type") };
        let distinct = names.iter().enumerate().all(|(i, n)| !names[..i].contains(n));
        let region = p.region()?;
        if distinct {
            if p.has_entry_args(region) {
                return p.err("entry block arguments were already defined");
            }
            let args = names.iter().zip(&ty.inputs).map(|(n, t)| p.new_arg(&n[1..], t.clone(), None)).collect();
            p.set_entry(region, args);
            p.shadow_region(region);
        } else if !p.has_entry_args(region) {
            return p.err("with recurring operands expected block arguments");
        }
        let op = ExpressionOp { defs, do_not_inline, region, defs_ty: ty.inputs, result, attrs: alloc::vec::Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
