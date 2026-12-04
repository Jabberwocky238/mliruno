#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("linalg.yield", custom, traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, ReturnLike), effects())]
pub struct Yield<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    pub values_ty: Vec<Type<'a>>,
}

impl Print for Yield<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if !self.values.is_empty() {
            let ids = p.ids();
            write!(p, " {}", ids.vs(&self.values, ", "))?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        if !self.values.is_empty() {
            write!(p, " : {}", Sep(&self.values_ty, ", "))?;
        }
        p.loc(&self.loc)
    }
}

impl Parse for Yield<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let mut values = Vec::new();
        if p.at(b'%') {
            values.push(p.value()?);
            while p.eat(",") {
                values.push(p.value()?);
            }
        }
        let attrs = p.opt_dict()?;
        let values_ty = if values.is_empty() { Vec::new() } else {
            p.expect(":")?;
            let mut ts = alloc::vec![p.ty()?];
            while p.eat(",") {
                ts.push(p.ty()?);
            }
            ts
        };
        let op = Yield { values, values_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
