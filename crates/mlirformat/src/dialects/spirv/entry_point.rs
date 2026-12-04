#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EntryPoint "GLCompute" @fn, @var1, @var2`
#[mlir::op("spirv.EntryPoint", custom, ods("execution_model" = C::DialectCases("spirv.execution_model", Pick::OneOf(&["Vertex", "TessellationControl", "TessellationEvaluation", "Geometry", "Fragment", "GLCompute", "Kernel", "RayGenerationKHR", "IntersectionKHR", "AnyHitKHR", "ClosestHitKHR", "MissKHR", "CallableKHR", "TaskEXT", "MeshEXT"])), "fn" = C::FlatSymbolRef))]
pub struct EntryPointOp<'a> {
    #[attr(dialect = "spirv.execution_model")]
    pub execution_model: Attribute<'a>,
    #[attr(name = "fn")]
    pub fn_: Attribute<'a>,
    pub interface: Attribute<'a>,
}

impl crate::common::Print for EntryPointOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (Some(model), Attribute::Array(vars)) = (case_in(&self.execution_model, "spirv.execution_model"), &self.interface) else { return self.print_generic(p) };
        if !self.attrs.is_empty() {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write!(p, " {} {}", Attribute::str(model), self.fn_)?;
        if !vars.is_empty() {
            write!(p, ", {}", crate::print::Sep(vars, ", "))?;
        }
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for EntryPointOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let model = p.string()?;
        let fn_ = p.attr()?;
        let mut vars = Vec::new();
        while p.eat(",") {
            vars.push(p.attr()?);
        }
        let execution_model = Attribute::dialect_with("spirv.execution_model", model);
        let op = EntryPointOp { execution_model, fn_, interface: Attribute::Array(vars), attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
