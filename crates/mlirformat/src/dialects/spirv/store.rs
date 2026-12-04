#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Store "Function" %ptr, %value ["Aligned", 4] : f32 {..}`
#[mlir::op("spirv.Store", custom, ods("memory_access" = C::Dialect("spirv.memory_access")))]
pub struct StoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: crate::ValueId,
    #[slot(value_ty)]
    pub value: crate::ValueId,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    pub ptr_ty: crate::Type<'a>,
    pub value_ty: crate::Type<'a>,
}

impl crate::common::Print for StoreOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some((class, pointee)) = pointer(&self.ptr_ty) else { return self.print_generic(p) };
        if pointee != self.value_ty || self.attrs.iter().any(|a| a.name == "memory_access" || a.name == "alignment") {
            return self.print_generic(p);
        }
        let Some(access) = memory_access_text(&self.memory_access, &self.alignment) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, " {} ", Attribute::str(&class))?;
        p.value(self.ptr)?;
        p.write_str(", ")?;
        p.value(self.value)?;
        p.write_str(&access)?;
        write!(p, " : {}", self.value_ty)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for StoreOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let class = class_and_pointer(p)?;
        let ptr = p.value()?;
        p.expect(",")?;
        let value = p.value()?;
        let (memory_access, alignment) = memory_access(p)?;
        p.expect(":")?;
        let value_ty = p.ty()?;
        let attrs = p.opt_dict()?;
        let ptr_ty = crate::dialects::spirv::SpirvType::ptr(value_ty.clone(), &class);
        let op = StoreOp { ptr, value, memory_access, alignment, ptr_ty, value_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
