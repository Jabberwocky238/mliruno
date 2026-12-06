use super::*;

#[mlir::op(
    "transform.affine.super_vectorize",
    format = "$target $vector_sizes (`fastest_varying_pattern` `=` $fastest_varying_pattern^)? (`vectorize_reductions` `=` $vectorize_reductions^)? attr-dict `:` type($target)"
)]
pub struct SuperVectorizeOp {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(dense = "i64")]
    pub vector_sizes: Attribute<'static>,
    #[attr(dense = "i64")]
    pub fastest_varying_pattern: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub vectorize_reductions: Option<Attribute<'static>>,
    pub target_ty: Type<'static>,
}
