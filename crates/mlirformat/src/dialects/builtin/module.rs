use super::*;

/// `module [@name] [attributes {..}] { .. }`：单个块、没有终结符
#[mlir::op(
    "builtin.module",
    default_dialect = "builtin",
    traits(HasOnlyGraphRegion, IsIsolatedFromAbove, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct ModuleOp {
    pub sym_name: Option<String>,
    pub sym_visibility: Option<String>,
    pub body: RegionId,
}

impl<'a> IRParse<'a> for ModuleOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        p.ws();
        let sym_name = if p.peek() == Some(b'@') { Some(String::from(p.symbol_name()?)) } else { None };
        let (mut attrs, mut sym_visibility) = (Vec::new(), None);
        for (n, a) in p.opt_attributes()? {
            let itn = p.interners();
            match (itn.sym_str(n), itn.attr_data(a)) {
                ("sym_visibility", AttrData::Str { text, .. }) => sym_visibility = Some(String::from(itn.sym_str(*text))),
                _ => attrs.push((n, a)),
            }
        }
        let body = p.region(ctx, ssa)?;
        if ssa.region(body).blocks().is_empty() {
            ssa.region_mut(body).add_block();
        }
        Ok(ModuleOp { sym_name, sym_visibility, body, attrs })
    }
}

impl IRPrint for ModuleOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        if let Some(n) = &self.sym_name {
            out.push(' ');
            out.push_str(&crate::Printer::symbol_text(n));
        }
        let itn = ssa.cfg().interners();
        let mut attrs = self.attrs.clone();
        if let Some(v) = &self.sym_visibility {
            attrs.push((itn.sym("sym_visibility"), crate::Body::str_attr(itn, v)));
            attrs.sort_by(|a, b| itn.sym_str(a.0).cmp(itn.sym_str(b.0)));
        }
        out.push_str(&p.attributes(itn, &attrs, &[]));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.body, false));
        out
    }
}

/// 符号：模块名（可以没有）；没有链接属性，按 `external`
impl crate::Symbol for ModuleOp {
    #[inline]
    fn name<'s>(&'s self, _: &'s mlircontext::Interners) -> &'s str {
        self.sym_name.as_deref().unwrap_or("")
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.as_deref())
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Interners) -> crate::Linkage {
        crate::Linkage::External
    }
}
