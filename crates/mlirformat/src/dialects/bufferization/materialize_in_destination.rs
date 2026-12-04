#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from bufferization_ops.rs ----

#[mlir::op("bufferization.materialize_in_destination", custom, results(result), effects(custom), ods("restrict" = C::Unit, "writable" = C::Unit), kinds(operands = [K::Tensor, K::Any]))]
pub struct MaterializeInDestination<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dest_ty)]
    pub dest: ValueId,
    pub restrict: bool,
    pub writable: bool,
    pub source_ty: Type<'a>,
    pub dest_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

impl Print for MaterializeInDestination<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        let ids = p.ids();
        write!(p, " {} in", ids.v(self.source))?;
        if self.restrict {
            p.write_str(" restrict")?;
        }
        if self.writable {
            p.write_str(" writable")?;
        }
        write!(p, " {}", ids.v(self.dest))?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : ({}, {}) -> ", self.source_ty, self.dest_ty)?;
        match self.result.as_slice() {
            [one] if !matches!(one, Type::Function(_)) => write!(p, "{one}")?,
            many => write!(p, "({})", Sep(many, ", "))?,
        }
        p.loc(&self.loc)
    }
}

impl Parse for MaterializeInDestination<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let source = p.value()?;
        p.expect_lit("in")?;
        let restrict = p.eat_kw("restrict");
        let writable = p.eat_kw("writable");
        let dest = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let ft = p.fn_ty()?;
        let [source_ty, dest_ty]: [Type<'_>; 2] = ft.inputs.try_into().or_else(|_| p.err("materialize_in_destination 要两个操作数类型"))?;
        let op = MaterializeInDestination { source, dest, restrict, writable, source_ty, dest_ty, result: ft.results, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
