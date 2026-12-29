use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.affine.super_vectorize",
    format = "$target $vector_sizes (`fastest_varying_pattern` `=` $fastest_varying_pattern^)? (`vectorize_reductions` `=` $vectorize_reductions^)? attr-dict `:` type($target)",
    traits(TransformOpInterface, TransformHandleTypeInterface(target), SuperVectorize(vector_sizes, fastest_varying_pattern), DenseI64ArrayAttr(vector_sizes), DenseI64ArrayAttr(fastest_varying_pattern), BoolAttr(vectorize_reductions))
)]
pub struct SuperVectorizeOp {
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub vector_sizes: Attr,
    #[attr(dense = "i64")]
    pub fastest_varying_pattern: Option<Attr>,
    #[attr(default = "false")]
    pub vectorize_reductions: Option<Attr>,
}
