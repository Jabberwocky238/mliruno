use super::*;

use mlircontext::{Attr, Sym, TypeData};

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
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub no_inline: bool,
    pub body: RegionId,
}

impl<'a> IRParse<'a> for FuncOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut sym_visibility = None;
        for v in ["private", "public", "nested"] {
            if p.eat_kw(v) {
                sym_visibility = Some(String::from(v));
                break;
            }
        }
        p.ws();
        let sym_name = String::from(p.symbol_name()?);
        let args = Args::parse(p)?;
        let (results, out_attrs) = Args::parse_results(p)?;
        let mut attrs: Vec<(Sym, Attr)> = Vec::new();
        let mut no_inline = false;
        for (n, a) in p.opt_attributes()? {
            if p.interners().sym_str(n) == "no_inline" {
                no_inline = true;
            } else {
                attrs.push((n, a));
            }
        }
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, args.named)? } else { p.empty_region(ssa) };
        Ok(FuncOp {
            sym_name,
            function_type: ssa.cfg().interners().ty(TypeData::Function { inputs: args.types.into(), results: results.into() }),
            sym_visibility,
            arg_attrs: Args::per_value(ssa.cfg().interners(), args.attrs),
            res_attrs: Args::per_value(ssa.cfg().interners(), out_attrs),
            no_inline,
            body,
            attrs,
        })
    }
}

impl IRPrint for FuncOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let (inputs, results) = match itn.ty_data(self.function_type) {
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
        out.push_str(&Args::print(p, ssa, entry, inputs, &self.arg_attrs));
        out.push_str(&Args::print_results(itn, results, &self.res_attrs));
        let mut attrs = self.attrs.clone();
        if self.no_inline {
            attrs.push((itn.sym("no_inline"), Attr::UNIT));
            attrs.sort_by(|a, b| itn.sym_str(a.0).cmp(itn.sym_str(b.0)));
        }
        out.push_str(&p.attributes(itn, &attrs, &[]));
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
    fn name<'s>(&'s self, _: &'s mlircontext::Interners) -> &'s str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.as_deref())
    }

    #[inline]
    fn linkage(&self, itn: &mlircontext::Interners) -> crate::Linkage {
        if self.visibility(itn) == crate::SymbolVisibility::Private { crate::Linkage::Internal } else { crate::Linkage::External }
    }
}
