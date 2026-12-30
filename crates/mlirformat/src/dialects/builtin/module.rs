use super::*;

/// `module [@name] [attributes {..}] { .. }`：单个块、没有终结符
#[mlir::op(
    "builtin.module",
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
            match (ctx.sym_str(n), ctx.attr_data(a)) {
                ("sym_visibility", AttrData::Str { text, .. }) => sym_visibility = Some(String::from(ctx.sym_str(*text))),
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
    const DEFAULT_DIALECT: &str = "builtin";

    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = String::new();
        if let Some(n) = &self.sym_name {
            out.push(' ');
            out.push_str(&crate::Printer::symbol_text(n));
        }
        let mut attrs = self.attrs.clone();
        if let Some(v) = &self.sym_visibility {
            attrs.push((ctx.sym("sym_visibility"), crate::Const::str_attr(ctx, v)));
            attrs.sort_by(|a, b| ctx.sym_str(a.0).cmp(ctx.sym_str(b.0)));
        }
        out.push_str(&p.attributes(ctx, &attrs, &[]));
        out.push(' ');
        out.push_str(&p.region(ctx, ssa, self.body, false));
        out
    }
}

/// 符号：模块名（可以没有）；没有链接属性，按 `external`
impl crate::Symbol for ModuleOp {
    #[inline]
    fn name<'s>(&'s self, _: &'s mlircontext::Context) -> &'s str {
        self.sym_name.as_deref().unwrap_or("")
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Context) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.as_deref())
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Context) -> crate::Linkage {
        crate::Linkage::External
    }
}
