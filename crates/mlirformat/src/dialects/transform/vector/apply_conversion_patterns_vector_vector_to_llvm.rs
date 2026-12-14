use super::*;

#[mlir::op(
    "transform.apply_conversion_patterns.vector.vector_to_llvm",
    format = "attr-dict",
    traits(BoolAttr(reassociate_fp_reductions), BoolAttr(force_32bit_vector_indices), BoolAttr(use_vector_alignment))
)]
pub struct ApplyVectorToLLVMConversionPatternsOp {
    #[attr(default = "false")]
    pub reassociate_fp_reductions: Option<Attribute<'static>>,
    #[attr(default = "true")]
    pub force_32bit_vector_indices: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub use_vector_alignment: Option<Attribute<'static>>,
}
