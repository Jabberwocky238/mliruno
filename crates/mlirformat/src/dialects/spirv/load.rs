#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Load "Function" %ptr ["Aligned", 4] {..} : f32`
#[mlir::op("spirv.Load", custom, results(value), ods("memory_access" = C::Dialect("spirv.memory_access")))]
pub struct LoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: crate::ValueId,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    pub ptr_ty: crate::Type<'a>,
    pub value: crate::Type<'a>,
}

impl crate::common::Print for LoadOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some((class, pointee)) = pointer(&self.ptr_ty) else { return self.print_generic(p) };
        if pointee != self.value || self.attrs.iter().any(|a| a.name == "memory_access" || a.name == "alignment") {
            return self.print_generic(p);
        }
        let Some(access) = memory_access_text(&self.memory_access, &self.alignment) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {} ", Attribute::str(&class))?;
        p.value(self.ptr)?;
        p.write_str(&access)?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.value)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for LoadOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let class = class_and_pointer(p)?;
        let ptr = p.value()?;
        let (memory_access, alignment) = memory_access(p)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let value = p.ty()?;
        let ptr_ty = crate::dialects::spirv::SpirvType::ptr(value.clone(), &class);
        let op = LoadOp { ptr, memory_access, alignment, ptr_ty, value, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
