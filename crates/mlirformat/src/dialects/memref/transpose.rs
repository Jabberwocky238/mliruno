#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.transpose %in (d0, d1) -> (d1, d0) {attrs} : t to u` (MemRefOps.cpp): the
/// permutation a bare affine map
#[mlir::op("memref.transpose", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::MemRef], results = [K::MemRef]))]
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
        let map = crate::dialects::hand::map_shown(p, &self.permutation).ok_or(fmt::Error)?;
        write!(p, " {map}")?;
        p.attr_dict("", &self.attrs, &["permutation"])?;
        write!(p, " : {} to {}", self.in_ty, self.result)?;
        p.loc(&self.loc)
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
        let permutation = crate::dialects::hand::map_attr(p, &alloc::format!("{dims} -> {results}"));
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let in_ty = p.ty()?;
        p.expect_lit("to")?;
        let result = p.ty()?;
        let op = TransposeOp { in_, permutation, in_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
