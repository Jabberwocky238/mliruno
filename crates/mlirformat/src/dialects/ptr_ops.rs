//! The ptr ops of a custom form of MLIR's C++

use crate::common::{Op, Parse, Print, Type};
use crate::mlir;
use crate::parser::{Parser, R};
use crate::printer::Printer;
use crate::ValueId;
use core::fmt::{self, Write};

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

/// `!ptr.ptr_metadata<t>`
fn metadata_of<'a>(t: &Type<'_>) -> Option<Type<'a>> {
    Parser::read(&alloc::format!("!ptr.ptr_metadata<{t}>"), |q| q.ty()).ok().map(|t| t.owned())
}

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
