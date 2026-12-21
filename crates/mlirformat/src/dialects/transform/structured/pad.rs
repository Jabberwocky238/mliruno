use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target (`pad_to_multiple_of` custom<DynamicIndexList>($pad_to_multiple_of, $static_pad_to_multiple_of)^)? (`use_prescribed_tensor_shapes` $use_prescribed_tensor_shapes^)? attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.pad",
    traits(TransformOpInterface, FunctionalStyleTransformOpTrait, ReportTrackingListenerFailuresOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(padded), TransformHandleTypeInterface(pad), TransformHandleTypeInterface(copy), Pad(padding_dimensions, pad_to_multiple_of, static_pad_to_multiple_of, nofold_flags, transpose_paddings, copy_back_op), ArrayAttr(padding_values), I64ArrayAttr(padding_dimensions), DenseI64ArrayAttr(static_pad_to_multiple_of), I64ArrayAttr(nofold_flags), StrAttr(copy_back_op))
)]
pub struct PadOp {
    pub target: ValueId,
    #[attr(default = "[]")]
    pub padding_values: Option<Attribute<'static>>,
    #[attr(default = "[]")]
    pub padding_dimensions: Option<Attribute<'static>>,
    pub pad_to_multiple_of: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_pad_to_multiple_of: Option<Attribute<'static>>,
    #[attr(default = "[]")]
    pub nofold_flags: Option<Attribute<'static>>,
    #[attr(default = "[]")]
    pub transpose_paddings: Option<Attribute<'static>>,
    #[attr(default = r#""bufferization.materialize_in_destination""#)]
    pub copy_back_op: Option<Attribute<'static>>,
    pub use_prescribed_tensor_shapes: bool,
    pub padded: Ty,
    pub pad: Ty,
    pub copy: Ty,
}

impl<'a> IRParse<'a> for PadOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.pad", false);
        let target = p.value(ssa)?;
        let mut sizes = Vec::new();
        if p.eat_kw("pad_to_multiple_of") {
            sizes = f.index_list(p, ssa, "static_pad_to_multiple_of")?;
        }
        if p.eat_kw("use_prescribed_tensor_shapes") {
            f.attr("use_prescribed_tensor_shapes", Attribute::Unit);
        }
        f.operand(target);
        f.operands(&sizes);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for PadOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let mut out = format!(" {}", p.value(self.target));
        if self.static_pad_to_multiple_of.is_some() {
            out.push_str(&format!(" pad_to_multiple_of {}", syntax::show_list(p, &self.pad_to_multiple_of, self.static_pad_to_multiple_of.as_ref())));
        }
        if self.use_prescribed_tensor_shapes {
            out.push_str(" use_prescribed_tensor_shapes");
        }
        let defaults = [("padding_values", "[]"), ("padding_dimensions", "[]"), ("nofold_flags", "[]"), ("transpose_paddings", "[]"), ("copy_back_op", "\"bufferization.materialize_in_destination\"")];
        out.push_str(&syntax::dict(p, ssa.interners(), &s, &["static_pad_to_multiple_of", "use_prescribed_tensor_shapes"], &defaults, false));
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}

impl PadOp {
    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
