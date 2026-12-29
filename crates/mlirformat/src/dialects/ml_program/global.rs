use super::*;

/// `ml_program.global private [mutable] @name[(初值)] : type {attrs}`
///
/// 可见性必须写（`custom<SymbolVisibility>`）；初值带自己的类型，可比 `type` 窄（`custom<TypedInitialValue>`）。
#[mlir::op(
    "ml_program.global",
    traits(ImmutableHasValue(is_mutable, value))
)]
pub struct GlobalOp {
    pub sym_name: String,
    #[name = "type"]
    #[attr]
    pub type_: Ty,
    pub is_mutable: bool,
    pub value: Option<Attribute<'static>>,
    pub sym_visibility: Option<String>,
}

impl<'a> IRParse<'a> for GlobalOp {
    fn ir_parse(_: &Context, _: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let sym_visibility = Some(parse_visibility(p)?);
        let is_mutable = p.eat_kw("mutable");
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        let value = if p.eat("(") {
            let a = p.attr()?.into_static();
            p.expect(")")?;
            // 同 MLIR：dense 初值按元素值打印（splat、浮点 APFloat 写法）
            Some(match mlircontext::Const::try_from(&a) {
                Ok(c) => c.into(),
                Err(()) => a,
            })
        } else {
            None
        };
        p.expect(":")?;
        let type_ = p.ty()?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(GlobalOp { sym_name, type_, is_mutable, value, sym_visibility, attrs })
    }
}

impl IRPrint for GlobalOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}", self.sym_visibility.as_deref().unwrap_or("public"));
        if self.is_mutable {
            out.push_str(" mutable");
        }
        out.push_str(&format!(" {}", crate::Printer::symbol_text(&self.sym_name)));
        if let Some(a) = &self.value {
            out.push_str(&format!("({a})"));
        }
        out.push_str(&format!(" : {}{}", crate::Printer::type_text(ssa.interners(), self.type_), p.attr_dict(&self.attrs, &[])));
        out
    }
}

/// 符号：`private` 的全局量按 `internal`，否则 `external`
impl crate::Symbol for GlobalOp {
    #[inline]
    fn name(&self) -> &str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.as_deref())
    }

    #[inline]
    fn linkage(&self) -> crate::Linkage {
        if self.visibility() == crate::SymbolVisibility::Private { crate::Linkage::Internal } else { crate::Linkage::External }
    }
}
