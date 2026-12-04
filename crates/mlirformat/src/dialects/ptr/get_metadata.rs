#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from ptr_ops.rs ----

/// `ptr.get_metadata %p : t` (PtrOps.td): the result `!ptr.ptr_metadata<t>`
#[mlir::op("ptr.get_metadata", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct GetMetadataOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for GetMetadataOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.ptr)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.ptr_ty)?;
        p.loc(&self.loc)
    }
}

impl Parse for GetMetadataOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let ptr = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ptr_ty = p.ty()?;
        let Some(result) = metadata_of(&ptr_ty) else { return p.err("no metadata type of the pointer") };
        let op = GetMetadataOp { ptr, ptr_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
