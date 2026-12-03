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
