#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.selection control(Flatten) -> i32 { .. }`
#[mlir::op("spirv.mlir.selection", custom, results(results), ods("selection_control" = C::Dialect("spirv.selection_control")))]
pub struct SelectionOp<'a> {
    #[attr(dialect = "spirv.selection_control")]
    pub selection_control: Attribute<'a>,
    pub body: crate::RegionId,
    pub results: Vec<crate::Type<'a>>,
}

impl crate::common::Print for SelectionOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let Some(control) = case_in(&self.selection_control, "spirv.selection_control") else { return self.print_generic(p) };
        if !self.attrs.is_empty() || control.contains('|') || p.entry_args(self.body).is_some_and(|a| !a.is_empty()) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        write_structured(p, Some(control), &self.results, self.body)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for SelectionOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let (selection_control, results, body) = structured(p, "spirv.selection_control")?;
        let op = SelectionOp { selection_control, body, results, attrs: Vec::new(), loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
