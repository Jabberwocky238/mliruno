#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SpecConstant @sym spec_id(1) = 42 : i32`
#[mlir::op("spirv.SpecConstant", custom, ods("sym_name" = C::Str))]
pub struct SpecConstantOp<'a> {
    pub sym_name: Attribute<'a>,
    pub default_value: Attribute<'a>,
}

impl crate::common::Print for SpecConstantOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let spec_id = self.attrs.iter().find(|a| a.name == "spec_id").and_then(|a| a.value.as_ref());
        let others = self.attrs.iter().any(|a| a.name != "spec_id");
        let (Some(name), false) = (symbol_text(&self.sym_name), others) else { return self.print_generic(p) };
        if spec_id.is_some_and(|s| !matches!(s, Attribute::Int { .. })) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        if let Some(Attribute::Int { lit, .. }) = spec_id {
            write!(p, " spec_id({lit})")?;
        }
        write!(p, " = {}", self.default_value)?;
        p.loc(&self.loc)
    }
}

impl crate::common::Parse for SpecConstantOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let sym_name = Attribute::str(&p.sym_name()?);
        let mut attrs = Vec::new();
        if p.eat_kw("spec_id") {
            p.expect("(")?;
            // (an integer written untyped: an i64, as MLIR reads it)
            let id = match p.attr()? {
                Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(crate::Type::int(64)) },
                a => a,
            };
            p.expect(")")?;
            attrs.push(crate::common::NamedAttr { name: "spec_id".into(), value: Some(id) });
        }
        p.expect("=")?;
        let default_value = p.attr()?;
        let op = SpecConstantOp { sym_name, default_value, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
