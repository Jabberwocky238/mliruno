use super::*;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target oilist( `matmul_packed_sizes` `=` custom<DynamicIndexList>($matmul_packed_sizes, $static_matmul_packed_sizes) (`matmul_padded_sizes_next_multiple_of` `=` $matmul_padded_sizes_next_multiple_of^)? `matmul_inner_dims_order` `=` $matmul_inner_dims_order ) attr-dict `:` functional-type(operands, results)`
#[mlir::op(
    "transform.structured.pack_greedily",
    traits(TransformOpInterface, ReportTrackingListenerFailuresOpTrait, TransformHandleTypeInterface(target), TransformHandleTypeInterface(matmul_packed_sizes), TransformHandleTypeInterface(packed_op), PackGreedily(matmul_packed_sizes, static_matmul_packed_sizes, matmul_padded_sizes_next_multiple_of, matmul_inner_dims_order), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<3>>(static_matmul_packed_sizes), ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<3>>(matmul_inner_dims_order))
)]
pub struct PackGreedilyOp {
    pub target: ValueId,
    pub matmul_packed_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub static_matmul_packed_sizes: Attribute<'static>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub matmul_padded_sizes_next_multiple_of: Attribute<'static>,
    #[attr(dense = "i64", default = "array<i64>")]
    pub matmul_inner_dims_order: Attribute<'static>,
    pub packed_op: Ty,
}

impl<'a> IRParse<'a> for PackGreedilyOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new("transform.structured.pack_greedily", false);
        let target = p.value(ssa)?;
        let mut sizes = Vec::new();
        if p.eat_kw("matmul_packed_sizes") {
            p.expect("=")?;
            sizes = f.index_list(p, ssa, "static_matmul_packed_sizes")?;
            if p.eat_kw("matmul_padded_sizes_next_multiple_of") {
                p.expect("=")?;
                let a = syntax::read_ints(p, 64)?;
                f.attr("matmul_padded_sizes_next_multiple_of", a);
            }
            if !p.eat_kw("matmul_inner_dims_order") {
                return p.err("expected `matmul_inner_dims_order`");
            }
            p.expect("=")?;
            let a = syntax::read_ints(p, 64)?;
            f.attr("matmul_inner_dims_order", a);
        }
        f.operand(target);
        f.operands(&sizes);
        f.read_dict(p)?;
        f.read_fn(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for PackGreedilyOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let s = self.state(ssa.interners());
        let mut out = format!(" {}", p.value(self.target));
        let packed = syntax::ints(Some(&self.static_matmul_packed_sizes));
        let order = syntax::ints(Some(&self.matmul_inner_dims_order));
        let padded = syntax::ints(Some(&self.matmul_padded_sizes_next_multiple_of));
        if !packed.is_empty() || !order.is_empty() || !padded.is_empty() {
            out.push_str(&format!(" matmul_packed_sizes = {}", syntax::show_index_list(p, &self.matmul_packed_sizes, &packed, &[])));
            if !padded.is_empty() {
                out.push_str(&format!(" matmul_padded_sizes_next_multiple_of = {}", syntax::show_ints(&self.matmul_padded_sizes_next_multiple_of)));
            }
            out.push_str(&format!(" matmul_inner_dims_order = {}", syntax::show_ints(&self.matmul_inner_dims_order)));
        }
        let d = syntax::dict(p, ssa.interners(), &s, &["static_matmul_packed_sizes", "matmul_padded_sizes_next_multiple_of", "matmul_inner_dims_order"], &[], false);
        out.push_str(&d);
        out.push_str(&syntax::show_fn(ssa, &s));
        out
    }
}
