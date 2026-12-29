use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target `packed_sizes` `=` custom<DynamicIndexList>($packed_sizes, $static_packed_sizes) attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.pack",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), TransformHandleTypeInterface(packed_sizes), TransformHandleTypeInterface(packed_op), DenseI64ArrayAttr(static_packed_sizes))
)]
pub struct PackOp {
    pub target: ValueId,
    pub packed_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub static_packed_sizes: Option<Attr>,
    pub packed_op: Ty,
}

impl<'a> IRParse<'a> for PackOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.pack", false);
        let target = p.value(ssa)?;
        if !p.eat_kw("packed_sizes") {
            return p.err("expected `packed_sizes`");
        }
        p.expect("=")?;
        let sizes = f.index_list(p, ssa, "static_packed_sizes")?;
        f.operand(target);
        f.operands(&sizes);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for PackOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let d = syntax::dict::<Self>(p, itn, &s, &["static_packed_sizes"], &[], false);
        format!(" {} packed_sizes = {}{d}{}", p.value(self.target), syntax::show_list(p, itn, &self.packed_sizes, self.static_packed_sizes), syntax::show_fn(ssa, &s))
    }
}
