use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target `to` (`padding_sizes` custom<DynamicIndexList>($padding_sizes, $static_padding_sizes)^)? (`pad_to_multiple_of` $pad_to_multiple_of^)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.pad_tiling_interface",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(padded), TransformHandleTypeInterface(pad), ArrayAttr(padding_values), DenseI64ArrayAttr(static_padding_sizes))
)]
pub struct PadTilingInterfaceOp {
    pub target: ValueId,
    #[attr(default = "[]")]
    pub padding_values: Option<Attr>,
    pub padding_sizes: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_padding_sizes: Option<Attr>,
    pub pad_to_multiple_of: bool,
    pub padded: Ty,
    pub pad: Ty,
}

impl<'a> IRParse<'a> for PadTilingInterfaceOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.pad_tiling_interface", false);
        let target = p.value(ssa)?;
        if !p.eat_kw("to") {
            return p.err("expected `to`");
        }
        let mut sizes = Vec::new();
        if p.eat_kw("padding_sizes") {
            sizes = f.index_list(p, ssa, "static_padding_sizes")?;
        }
        if p.eat_kw("pad_to_multiple_of") {
            f.attr("pad_to_multiple_of", Attr::UNIT);
        }
        f.operand(target);
        f.operands(&sizes);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for PadTilingInterfaceOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let mut out = format!(" {} to", p.value(self.target));
        if self.static_padding_sizes.is_some() {
            out.push_str(&format!(" padding_sizes {}", syntax::show_list(p, itn, &self.padding_sizes, self.static_padding_sizes)));
        }
        if self.pad_to_multiple_of {
            out.push_str(" pad_to_multiple_of");
        }
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["static_padding_sizes", "pad_to_multiple_of"], &[("padding_values", "[]")], false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

impl PadTilingInterfaceOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
