#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CompositeExtract %v[0 : i32] : vector<4xf32>`
#[mlir::op("spirv.CompositeExtract", custom, results(component), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects())]
pub struct CompositeExtractOp<'a> {
    #[slot(composite_ty)]
    pub composite: crate::ValueId,
    pub indices: Attribute<'a>,
    pub composite_ty: crate::Type<'a>,
    pub component: crate::Type<'a>,
}

impl crate::common::Print for CompositeExtractOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if !self.attrs.is_empty() || element_at(&self.composite_ty, &self.indices).as_ref() != Some(&self.component) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.composite)?;
        write!(p, "{} : {}", self.indices, self.composite_ty)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for CompositeExtractOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let composite = p.value()?;
        let indices = p.attr()?;
        p.expect(":")?;
        let composite_ty = p.ty()?;
        let Some(component) = element_at(&composite_ty, &indices) else { return p.err("indices pick no element of the composite type") };
        let op = CompositeExtractOp { composite, indices, composite_ty, component, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
