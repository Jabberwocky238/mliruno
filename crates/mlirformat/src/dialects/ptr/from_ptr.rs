#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.from_ptr %p [metadata %m] : t -> u` (PtrOps.td): the metadata `!ptr.ptr_metadata<u>`
#[mlir::op("ptr.from_ptr", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct FromPtrOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(metadata_ty)]
    pub metadata: alloc::vec::Vec<ValueId>,
    pub ptr_ty: Type<'a>,
    pub metadata_ty: alloc::vec::Vec<Type<'a>>,
    pub result: Type<'a>,
}

impl Print for FromPtrOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.ptr)?;
        if let Some(m) = self.metadata.first() {
            p.write_str(" metadata ")?;
            p.value(*m)?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        // the `!ptr.ptr` written without its name
        let full = alloc::format!("{}", self.ptr_ty);
        let shown = full.strip_prefix("!ptr.ptr").filter(|r| r.starts_with('<')).unwrap_or(&full);
        write!(p, " : {shown} -> {}", self.result)?;
        p.loc(&self.loc)
    }
}

impl Parse for FromPtrOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let ptr = p.value()?;
        let metadata: alloc::vec::Vec<ValueId> = if p.eat_kw("metadata") { alloc::vec![p.value()?] } else { alloc::vec::Vec::new() };
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ptr_ty = p.stripped_ty("ptr.ptr")?;
        p.expect("->")?;
        let result = p.ty()?;
        let metadata_ty = match metadata.len() {
            0 => alloc::vec::Vec::new(),
            _ => match metadata_of(&result) {
                Some(t) => alloc::vec![t],
                None => return p.err("no metadata type of the result"),
            },
        };
        let op = FromPtrOp { ptr, metadata, ptr_ty, metadata_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
