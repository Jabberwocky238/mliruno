use super::*;

use mlircontext::Attr;

/// `emitc.global [extern] [static] [const] @name : type [= value] {attrs}`（上游 `custom<EmitCGlobalOpTypeAndInitialValue>`）
#[mlir::op("emitc.global")]
pub struct GlobalOp {
    pub sym_name: String,
    #[name = "type"]
    #[attr]
    pub type_: Ty,
    pub initial_value: Option<Attr>,
    pub extern_specifier: bool,
    pub static_specifier: bool,
    pub const_specifier: bool,
}

impl<'a> IRParse<'a> for GlobalOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let extern_specifier = p.eat_kw("extern");
        let static_specifier = p.eat_kw("static");
        let const_specifier = p.eat_kw("const");
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        p.expect(":")?;
        let (type_, initial_value) = parse_type_and_initial_value(ssa.cfg().interners(), p)?;
        let attrs = p.opt_dict()?;
        Ok(GlobalOp { sym_name, type_, initial_value, extern_specifier, static_specifier, const_specifier, attrs })
    }
}

impl IRPrint for GlobalOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        for (on, kw) in [(self.extern_specifier, " extern"), (self.static_specifier, " static"), (self.const_specifier, " const")] {
            if on {
                out.push_str(kw);
            }
        }
        out.push_str(&format!(" {} : {}", Printer::symbol_text(&self.sym_name), print_type_and_initial_value(ssa.cfg().interners(), self.type_, self.initial_value)));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]));
        out
    }
}

/// 符号：`static` 的全局量按 `internal`，否则 `external`
impl crate::Symbol for GlobalOp {
    #[inline]
    fn name<'s>(&'s self, _: &'s mlircontext::Interners) -> &'s str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(None)
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Interners) -> crate::Linkage {
        if self.static_specifier { crate::Linkage::Internal } else { crate::Linkage::External }
    }
}
