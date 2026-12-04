#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CopyMemory  "Function" %t,  "Function" %s ["Volatile"],  ["Aligned", 4] : f32`
/// (MemoryOps.cpp), MLIR's spacing kept
#[mlir::op("spirv.CopyMemory", custom, ods("memory_access" = C::Dialect("spirv.memory_access"), "source_memory_access" = C::Dialect("spirv.memory_access")))]
pub struct CopyMemoryOp<'a> {
    #[slot(target_ty)]
    pub target: crate::ValueId,
    #[slot(source_ty)]
    pub source: crate::ValueId,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(dialect = "spirv.memory_access")]
    pub source_memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub source_alignment: Option<Attribute<'a>>,
    pub target_ty: crate::Type<'a>,
    pub source_ty: crate::Type<'a>,
}

impl crate::common::Print for CopyMemoryOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some((target_class, pointee)), Some((source_class, _))) = (pointer(&self.target_ty), pointer(&self.source_ty)) else { return self.print_generic(p) };
        let Some(first) = memory_access_text(&self.memory_access, &self.alignment) else { return self.print_generic(p) };
        // (MLIR prints the target's where the source has none, which reads back as the
        // source's: the source's own here, the text read back the op)
        let Some(second) = memory_access_text(&self.source_memory_access, &self.source_alignment) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, "  \"{target_class}\" ")?;
        p.value(self.target)?;
        write!(p, ",  \"{source_class}\" ")?;
        p.value(self.source)?;
        write!(p, "{first}, {second}")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {pointee}")
    }
}

impl crate::common::Parse for CopyMemoryOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let target_class = p.string()?;
        let target = p.value()?;
        p.expect(",")?;
        let source_class = p.string()?;
        let source = p.value()?;
        let read = memory_access;
        let (memory_access, alignment) = read(p)?;
        let (source_memory_access, source_alignment) = if p.eat(",") { read(p)? } else { (None, None) };
        let mut attrs = p.opt_dict()?;
        p.expect(":")?;
        let pointee = p.ty()?;
        attrs.extend(p.opt_dict()?);
        let (Some(target_ty), Some(source_ty)) = (pointer_to(&pointee, &target_class), pointer_to(&pointee, &source_class)) else { return p.err("no pointer of the storage class") };
        let op = CopyMemoryOp { target, source, memory_access, alignment, source_memory_access, source_alignment, target_ty, source_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
