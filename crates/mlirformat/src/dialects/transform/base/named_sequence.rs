use super::*;

use mlircontext::{Attr, Interners, TypeData};

use crate::ir::{parse_args, parse_results, per_value, print_args, print_results};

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
    pub arg_attrs: Option<Attr>,
    pub res_attrs: Option<Attr>,
    pub body: RegionId,
}

impl<'a> IRParse<'a> for NamedSequenceOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut sym_visibility = None;
        for v in ["private", "public", "nested"] {
            if p.eat_kw(v) {
                sym_visibility = Some(String::from(v));
                break;
            }
        }
        p.ws();
        let sym_name = p.symbol_name()?;
        let args = parse_args(p)?;
        let (results, out_attrs) = parse_results(p)?;
        let attrs = p.opt_attributes()?;
        p.ws();
        let body = if p.peek() == Some(b'{') { p.region_with_entry(ctx, ssa, args.named)? } else { p.empty_region(ssa) };
        let itn = ssa.cfg().interners();
        Ok(NamedSequenceOp {
            sym_name,
            function_type: itn.ty(TypeData::Function { inputs: args.types.into(), results: results.into() }),
            sym_visibility,
            arg_attrs: per_value(itn, args.attrs),
            res_attrs: per_value(itn, out_attrs),
            body,
            attrs,
        })
    }
}

impl IRPrint for NamedSequenceOp {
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
        out.push_str(&Printer::symbol_text(&self.sym_name));
        let entry = ssa.region(self.body).blocks().first().copied();
        out.push_str(&print_args(p, ssa, entry, inputs, &self.arg_attrs));
        out.push_str(&print_results(itn, results, &self.res_attrs));
        out.push_str(&p.attributes(itn, &self.attrs, &[]));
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
    fn name<'s>(&'s self, _: &'s Interners) -> &'s str {
        &self.sym_name
    }

    #[inline]
    fn visibility(&self, _: &Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::from_word(self.sym_visibility.as_deref())
    }

    #[inline]
    fn linkage(&self, _: &Interners) -> crate::Linkage {
        crate::Linkage::External
    }
}
