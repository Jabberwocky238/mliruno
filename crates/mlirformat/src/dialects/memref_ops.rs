//! The memref ops of a custom form of MLIR's C++

use crate::common::{Attribute, Op, Parse, Print, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::{Printer, Sep};
use crate::{RegionId, ValueId};
use alloc::vec::Vec;
use core::fmt::{self, Write};

/// `memref.alloca_scope -> (types) { .. } {attrs}` (MemRefOps.cpp): the terminator left out
/// where nothing is returned
#[mlir::op("memref.alloca_scope", custom, results(results))]
pub struct AllocaScopeOp<'a> {
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub results: Vec<Type<'a>>,
}

impl Print for AllocaScopeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        if !self.results.is_empty() {
            write!(p, " -> ({})", Sep(&self.results, ", "))?;
        }
        p.write_char(' ')?;
        if self.results.is_empty() {
            p.region_body(self.body_region, "memref.alloca_scope.return")?;
        } else {
            p.region(self.body_region, false)?;
        }
        p.attr_dict("", &self.attrs, &[])
    }
}

impl Parse for AllocaScopeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let body_region = p.region()?;
        p.close_region(body_region, "memref.alloca_scope.return");
        let op = AllocaScopeOp { body_region, results, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `memref.transpose %in (d0, d1) -> (d1, d0) {attrs} : t to u` (MemRefOps.cpp): the
/// permutation a bare affine map
#[mlir::op("memref.transpose", custom, results(result))]
pub struct TransposeOp<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub permutation: Attribute<'a>,
    pub in_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for TransposeOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.in_)?;
        let map = super::hand::map_shown(p, &self.permutation).ok_or(fmt::Error)?;
        write!(p, " {map}")?;
        p.attr_dict("", &self.attrs, &["permutation"])?;
        write!(p, " : {} to {}", self.in_ty, self.result)
    }
}

impl Parse for TransposeOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let in_ = p.value()?;
        p.ws();
        let dims = p.group()?;
        p.expect("->")?;
        p.ws();
        let results = p.group()?;
        let permutation = super::hand::map_attr(p, &alloc::format!("{dims} -> {results}"));
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let in_ty = p.ty()?;
        p.expect_lit("to")?;
        let result = p.ty()?;
        let op = TransposeOp { in_, permutation, in_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
