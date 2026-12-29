use super::*;

use mlircontext::{NamedAttr, TypeData};

use crate::function::{parse_args, parse_results, per_value, print_args, print_results};

/// `transform.named_sequence [private] @name(%arg0: t {attrs}, ..) [-> (r, ..)] [attributes {..}] [{ body }]`
///
/// 同 `func.func`（MLIR 的 `function_interface_impl::parseFunctionOp` / `printFunctionOp`）；没有函数体时是声明。
#[mlir::op(
    "transform.named_sequence",
    traits(TransformOpInterface, IsIsolatedFromAbove),
    verify(NamedSequence(function_type, body))
)]
pub struct NamedSequenceOp {
    pub sym_name: String,
    #[attr]
    pub function_type: Ty,
    pub sym_visibility: Option<String>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub body: RegionId,
}

impl<'a> IRParse<'a> for NamedSequenceOp {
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
        let attrs: Vec<NamedAttr<'static>> = p.opt_attributes()?.into_iter().map(IntoStatic::into_static).collect();
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, args.named)? } else { p.empty_region(ssa) };
        Ok(NamedSequenceOp {
            sym_name,
            function_type: ssa.interners().ty(TypeData::Function { inputs: args.types.into(), results: results.into() }),
            sym_visibility,
            arg_attrs: per_value(args.attrs),
            res_attrs: per_value(out_attrs),
            body,
            attrs,
        })
    }
}

impl IRPrint for NamedSequenceOp {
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
        out.push_str(&p.attributes(&self.attrs, &[]));
        if entry.is_some() {
            out.push(' ');
            out.push_str(&p.region(ctx, ssa, self.body, false));
        }
        out
    }
}

/// 符号：没有链接属性，按 `external`
impl crate::Symbol for NamedSequenceOp {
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
        crate::Linkage::External
    }
}
