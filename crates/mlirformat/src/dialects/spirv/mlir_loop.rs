#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.loop control(Unroll) -> i32 { .. }`
#[mlir::op("spirv.mlir.loop", custom, results(results), ods("loop_control" = C::Dialect("spirv.loop_control")))]
pub struct LoopOp<'a> {
    #[attr(dialect = "spirv.loop_control")]
    pub loop_control: Attribute<'a>,
    pub body: crate::RegionId,
    pub results: Vec<crate::Type<'a>>,
}

impl crate::common::Print for LoopOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(control) = case_in(&self.loop_control, "spirv.loop_control") else { return self.print_generic(p) };
        if !self.attrs.is_empty() || control.contains('|') || p.entry_args(self.body).is_some_and(|a| !a.is_empty()) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write_structured(p, Some(control), &self.results, self.body)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for LoopOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (loop_control, results, body) = structured(p, "spirv.loop_control")?;
        let op = LoopOp { loop_control, body, results, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
