#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`affine.apply #map(%i)[%n]`: the map applied to its operands."]
#[mlir::op("affine.apply", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Index]))]
pub struct Apply<'a> {
    #[slot(operands_ty, name = "mapOperands")]
    pub map_operands: Vec<ValueId>,
    pub map: Attribute<'a>,
    #[dtype(name = "mapOperands_ty", is = index)]
    pub operands_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

impl Print for Apply<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let alias = |n: &str| p.alias(n).map(String::from);
        match dims_of(&self.map, &alias, self.map_operands.len()) {
            Some(dims) => {
                p.op_name(Self::spec().name)?;
                write_call(p, &self.map, &self.map_operands, dims)?;
                p.attr_dict("", &self.attrs, &[])
            }
            None => self.print_generic(p),
        }
    }
}

impl Parse for Apply<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let map = p.attr()?;
        let map_operands = read_call(p)?;
        let op =
            Apply {
                map_operands,
                map,
                operands_ty: Type::Index,
                result: Type::Index,
                attrs: p.opt_dict()?,
                loc: p.opt_loc()?,
            };
        Self::owned(op, p)
    }
}
