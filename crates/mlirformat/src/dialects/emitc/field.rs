use super::*;

/// `emitc.field @name : type [= value] {attrs}`（上游 `custom<EmitCFieldOpTypeAndInitialValue>`）
#[mlir::op("emitc.field")]
pub struct FieldOp {
    pub sym_name: String,
    #[name = "type"]
    #[attr]
    pub type_: Ty,
    pub initial_value: Option<Attribute<'static>>,
}

impl<'a> IRParse<'a> for FieldOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        p.expect(":")?;
        let (type_, initial_value) = parse_type_and_initial_value(ssa.interners(), p)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(FieldOp { sym_name, type_, initial_value, attrs })
    }
}

impl IRPrint for FieldOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {} : {}", Printer::symbol_text(&self.sym_name), print_type_and_initial_value(ssa.interners(), self.type_, &self.initial_value));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}

/// 符号（类的成员）
impl crate::Symbol for FieldOp {
    #[inline]
    fn name(&self) -> &str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(None)
    }

    #[inline]
    fn linkage(&self) -> crate::Linkage {
        crate::Linkage::External
    }
}
