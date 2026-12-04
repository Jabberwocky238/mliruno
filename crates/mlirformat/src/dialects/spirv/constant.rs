#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Constant 1 : i32`, `spirv.Constant [..] : !spirv.array<..>`: the value, then the type
/// where the value has none of its own or is an array or a struct
#[mlir::op("spirv.Constant", custom, results(constant), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    pub constant: crate::Type<'a>,
}

impl ConstantOp<'_> {
    pub(super) fn aggregate(t: &crate::Type<'_>) -> bool {
        matches!(t, crate::Type::Extended(e) if e.name == "spirv.array" || e.name == "spirv.struct")
    }
}

impl crate::common::Print for ConstantOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        // the custom form has no attributes; nor a type the value does not tell, but where the
        // type is an array or a struct
        let shown = attr_type(&self.value);
        if !self.attrs.is_empty() || (!Self::aggregate(&self.constant) && shown.as_ref() != Some(&self.constant)) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {}", self.value)?;
        if Self::aggregate(&self.constant) {
            write!(p, " : {}", self.constant)?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for ConstantOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let value = p.attr()?;
        let mut ty = attr_type(&value);
        let tensor = |t: &Option<crate::Type<'_>>| matches!(t, Some(crate::Type::Shaped(s)) if s.kind == crate::common::ShapedKind::Tensor);
        if ty.is_none() || tensor(&ty) {
            p.expect(":")?;
            ty = Some(p.ty()?);
        } else if matches!(&ty, Some(crate::Type::Extended(e)) if e.name == "spirv.arm.tensor") && p.eat(":") {
            ty = Some(p.ty()?);
        }
        let Some(constant) = ty else { return p.err("expected a type") };
        let op = ConstantOp { value, constant, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
