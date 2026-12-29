use super::*;

use mlircontext::Attr;

use crate::dialects::transform::syntax;

/// MLIR 的格式：`$target oilist( `vector_sizes` custom<DynamicIndexList>( $vector_sizes, $static_vector_sizes, $scalable_sizes)) attr-dict `:` type($target)(`,`type($vector_sizes)^)?`
#[mlir::op(
    "transform.structured.vectorize",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), Vectorize(static_vector_sizes, scalable_sizes), DenseI64ArrayAttr(static_vector_sizes), DenseBoolArrayAttr(scalable_sizes))
)]
pub struct VectorizeOp {
    pub target: ValueId,
    pub vector_sizes: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_vector_sizes: Option<Attr>,
    pub vectorize_nd_extract: bool,
    pub assume_dynamic_dims_match_vec_sizes: bool,
    pub create_named_contraction: bool,
    #[attr(dense = "i1")]
    pub scalable_sizes: Option<Attr>,
}

impl<'a> IRParse<'a> for VectorizeOp {
    #[allow(unused_variables)]
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut f = syntax::Form::new(p.interners(), "transform.structured.vectorize", false);
        let target = p.value(ssa)?;
        let mut sizes = Vec::new();
        if p.eat_kw("vector_sizes") {
            sizes = f.scalable_list(p, ssa, "static_vector_sizes", "scalable_sizes")?;
        }
        f.operand(target);
        f.operands(&sizes);
        f.read_dict(p)?;
        f.read_operand_types(p, ssa)?;
        f.finish(ssa, p)
    }
}

impl IRPrint for VectorizeOp {
    #[allow(unused_variables)]
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let s = self.to_op(itn);
        let mut out = format!(" {}", p.value(self.target));
        if self.static_vector_sizes.is_some() {
            let l = syntax::show_index_list(p, &self.vector_sizes, syntax::ints(itn, self.static_vector_sizes), &syntax::bools(itn, self.scalable_sizes));
            out.push_str(&format!(" vector_sizes {l}"));
        }
        out.push_str(&syntax::dict::<Self>(p, itn, &s, &["static_vector_sizes", "scalable_sizes"], &[], false));
        out.push_str(&syntax::show_operand_types(ssa, &s));
        out
    }
}
