#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CompositeInsert %x, %v[0 : i32] : f32 into vector<4xf32>`
#[mlir::op("spirv.CompositeInsert", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, UsableInSpecConstantOp), effects())]
pub struct CompositeInsertOp<'a> {
    #[slot(object_ty)]
    pub object: crate::ValueId,
    #[slot(composite_ty)]
    pub composite: crate::ValueId,
    pub indices: Attribute<'a>,
    pub object_ty: crate::Type<'a>,
    pub composite_ty: crate::Type<'a>,
    pub result: crate::Type<'a>,
}

impl crate::common::Print for CompositeInsertOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if !self.attrs.is_empty() || self.result != self.composite_ty {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.object)?;
        p.write_str(", ")?;
        p.value(self.composite)?;
        write!(p, "{} : {} into {}", self.indices, self.object_ty, self.composite_ty)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for CompositeInsertOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let object = p.value()?;
        p.expect(",")?;
        let composite = p.value()?;
        let indices = p.attr()?;
        p.expect(":")?;
        let object_ty = p.ty()?;
        p.expect_lit("into")?;
        let composite_ty = p.ty()?;
        let op = CompositeInsertOp { object, composite, indices, object_ty, result: composite_ty.clone(), composite_ty, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
