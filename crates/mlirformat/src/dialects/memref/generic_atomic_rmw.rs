#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.generic_atomic_rmw %m[%i] : t { ^bb0(%cur: e): .. } {attrs}` (MemRefOps.cpp): the
/// result the memref's element
#[mlir::op("memref.generic_atomic_rmw", custom, results(result), traits(SingleBlock, SingleBlockImplicitTerminator = crate::dialects::memref::AtomicYieldOp), effects(read(operand = 0), write(operand = 0)))]
pub struct GenericAtomicRMWOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub atomic_body: RegionId,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for GenericAtomicRMWOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.memref)?;
        p.write_char('[')?;
        p.values(&self.indices, ", ")?;
        write!(p, "] : {} ", self.memref_ty)?;
        p.region(self.atomic_body, true)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for GenericAtomicRMWOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (memref, indices) = subscript(p)?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let atomic_body = p.region()?;
        let attrs = p.opt_dict()?;
        let Some(result) = memref_ty.shaped().map(|s| (*s.elem).clone()) else { return p.err("expected a memref") };
        let op = GenericAtomicRMWOp { memref, indices, atomic_body, memref_ty, indices_ty: Type::Index, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
