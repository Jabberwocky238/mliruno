use super::*;

use mlircontext::{Attr, TypeData};

/// `ml_program.subgraph [private] @name(%arg0: t, ..) [-> (r, ..)] [attributes {..}] [{ body }]`：图 region 的函数，以 `ml_program.output` 结束
#[mlir::op(
    "ml_program.subgraph",
    traits(HasOnlyGraphRegion, IsIsolatedFromAbove, SingleBlock)
)]
pub struct SubgraphOp {
    pub sym_name: String,
    #[attr]
    pub function_type: Ty,
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub sym_visibility: Option<String>,
    pub body: RegionId,
}

impl<'a> IRParse<'a> for SubgraphOp {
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
        let attrs = p.opt_attributes()?;
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, args.named)? } else { p.empty_region(ssa) };
        Ok(SubgraphOp {
            sym_name,
            function_type: ssa.cfg().interners().ty(TypeData::Function { inputs: args.types.into(), results: results.into() }),
            arg_attrs: Args::per_value(ssa.cfg().interners(), args.attrs),
            res_attrs: Args::per_value(ssa.cfg().interners(), out_attrs),
            sym_visibility,
            body,
            attrs,
        })
    }
}

impl IRPrint for SubgraphOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let (inputs, results) = match ssa.cfg().interners().ty_data(self.function_type) {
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
        out.push_str(&Args::print_results(ssa.cfg().interners(), results, &self.res_attrs));
        out.push_str(&p.attributes(ssa.cfg().interners(), &self.attrs, &[]));
        if entry.is_some() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.body, false));
        }
        out
    }
}

/// 符号：`private` 按 `internal`，否则 `external`
impl crate::Symbol for SubgraphOp {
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
