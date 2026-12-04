#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.reduce(%shape, %a, %b) : t -> (u, v) { ^bb0(..): .. } {attrs}` (Shape.cpp): the init
/// values the result types, `, ` after the shape even with none
#[mlir::op("shape.reduce", custom, results(result), traits(SingleBlock, SingleBlockImplicitTerminator = crate::dialects::shape::YieldOp))]
pub struct ReduceOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    #[slot(init_vals_ty, name = "initVals")]
    pub init_vals: Vec<ValueId>,
    pub region: RegionId,
    pub shape_ty: Type<'a>,
    pub init_vals_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

impl Print for ReduceOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.shape)?;
        p.write_str(", ")?;
        p.values(&self.init_vals, ", ")?;
        write!(p, ") : {}", self.shape_ty)?;
        if !self.result.is_empty() {
            p.write_str(" -> ")?;
            p.arrow_types(&self.result)?;
        }
        p.write_char(' ')?;
        p.region(self.region, true)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for ReduceOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let shape = p.value()?;
        let mut init_vals = Vec::new();
        while p.eat(",") {
            if p.at(b')') {
                break;
            }
            init_vals.push(p.value()?);
        }
        p.expect(")")?;
        p.expect(":")?;
        let shape_ty = p.ty()?;
        let result = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
        if result.len() != init_vals.len() {
            return p.err(alloc::format!("{} operands present, but expected {}", init_vals.len(), result.len()));
        }
        let region = p.region()?;
        let attrs = p.opt_dict()?;
        let op = ReduceOp { shape, init_vals, region, shape_ty, init_vals_ty: result.clone(), result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
