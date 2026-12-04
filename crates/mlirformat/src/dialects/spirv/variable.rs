#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Variable init(%v) bind(0, 1) {..} : !spirv.ptr<f32, Function>`
#[mlir::op("spirv.Variable", custom, results(pointer), ods("storage_class" = C::DialectCases("spirv.storage_class", Pick::OneOf(&["UniformConstant", "Input", "Uniform", "Output", "Workgroup", "CrossWorkgroup", "Private", "Function", "Generic", "PushConstant", "AtomicCounter", "Image", "StorageBuffer", "CallableDataKHR", "IncomingCallableDataKHR", "RayPayloadKHR", "HitAttributeKHR", "IncomingRayPayloadKHR", "ShaderRecordBufferKHR", "PhysicalStorageBuffer", "TaskPayloadWorkgroupEXT", "CodeSectionINTEL", "DeviceOnlyINTEL", "HostOnlyINTEL"]))))]
pub struct VariableOp<'a> {
    #[slot(initializer_ty)]
    pub initializer: Vec<crate::ValueId>,
    #[attr(dialect = "spirv.storage_class")]
    pub storage_class: Attribute<'a>,
    pub initializer_ty: Vec<crate::Type<'a>>,
    pub pointer: crate::Type<'a>,
}

impl crate::common::Print for VariableOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some((class, pointee)) = pointer(&self.pointer) else { return self.print_generic(p) };
        let stored = matches!(&self.storage_class, Attribute::Extended { ext, .. } if ext.inner() == Some(&*class));
        if !stored || self.initializer.len() > 1 || self.initializer_ty.iter().any(|t| *t != pointee) || self.attrs.iter().any(|a| a.name == "storage_class") {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        if let [init] = self.initializer.as_slice() {
            p.write_str(" init(")?;
            p.value(*init)?;
            p.write_char(')')?;
        }
        write_decorations(p, &self.attrs, &[])?;
        write!(p, " : {}", self.pointer)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for VariableOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let mut initializer = Vec::new();
        if p.eat_kw("init") {
            p.expect("(")?;
            initializer.push(p.value()?);
            p.expect(")")?;
        }
        let attrs = decorations(p)?;
        p.expect(":")?;
        let pointer_ty = p.ty()?;
        let Some((class, pointee)) = pointer(&pointer_ty) else { return p.err("expected spirv.ptr type") };
        let initializer_ty = if initializer.is_empty() { Vec::new() } else { alloc::vec![pointee] };
        let storage_class = Attribute::dialect_with("spirv.storage_class", &class);
        let op = VariableOp { initializer, storage_class, initializer_ty, pointer: pointer_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
