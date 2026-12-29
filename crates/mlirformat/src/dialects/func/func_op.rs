use super::*;

use mlircontext::TypeData;

/// `func.func [private] @name(%arg0: t {attrs}, ..) [-> (r {attrs}, ..)] [attributes {..}] [{ body }]`
///
/// 没有函数体（声明）时参数只写类型：`func.func private @f(i32) -> i32`。
#[mlir::op(
    "func.func",
    default_dialect = "func",
    traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove, DictArrayAttr(arg_attrs, res_attrs)),
    verify(EntryMatchesSignature(function_type, body))
)]
pub struct FuncOp {
    pub sym_name: String,
    #[attr]
    pub function_type: Ty,
    pub sym_visibility: Option<String>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub no_inline: bool,
    pub body: RegionId,
}

impl<'a> IRParse<'a> for FuncOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut sym_visibility = None;
        for v in ["private", "public", "nested"] {
            if p.eat_kw(v) {
                sym_visibility = Some(String::from(v));
                break;
            }
        }
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        let args = parse_args(p)?;
        let (results, out_attrs) = parse_results(p)?;
        let mut attrs: Vec<NamedAttr<'static>> = Vec::new();
        let mut no_inline = false;
        for a in p.opt_attributes()? {
            if &*a.name == "no_inline" {
                no_inline = true;
            } else {
                attrs.push(a.into_static());
            }
        }
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, args.named)? } else { p.empty_region(ssa) };
        Ok(FuncOp {
            sym_name,
            function_type: ssa.interners().ty(TypeData::Function { inputs: args.types.into(), results: results.into() }),
            sym_visibility,
            arg_attrs: per_value(args.attrs),
            res_attrs: per_value(out_attrs),
            no_inline,
            body,
            attrs,
        })
    }
}

impl IRPrint for FuncOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let (inputs, results) = match ssa.interners().ty_data(self.function_type) {
            TypeData::Function { inputs, results } => (&inputs[..], &results[..]),
            _ => (&[][..], &[][..]),
        };
        let mut out = String::from(" ");
        if let Some(v) = &self.sym_visibility {
            out.push_str(v);
            out.push(' ');
        }
        out.push_str(&crate::Printer::symbol_text(&self.sym_name));
        let entry = ssa.region(self.body).blocks().first().copied();
        out.push_str(&print_args(p, ssa, entry, inputs, &self.arg_attrs));
        out.push_str(&print_results(ssa.interners(), results, &self.res_attrs));
        let mut attrs = self.attrs.clone();
        if self.no_inline {
            attrs.push(mlircontext::NamedAttr::of("no_inline", Attribute::Unit));
            attrs.sort_by(|a, b| a.name.cmp(&b.name));
        }
        out.push_str(&p.attributes(&attrs, &[]));
        if entry.is_some() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.body, false));
        }
        out
    }
}

/// 符号：`private` 的函数只在模块内用，链接属性按 `internal`（同 convert-func-to-llvm 之后 ulang 的处理），否则 `external`
impl crate::Symbol for FuncOp {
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
