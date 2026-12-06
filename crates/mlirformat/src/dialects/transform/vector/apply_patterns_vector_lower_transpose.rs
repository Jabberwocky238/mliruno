use super::*;

#[mlir::op(
    "transform.apply_patterns.vector.lower_transpose",
    format = "oilist ( `lowering_strategy` `=` $lowering_strategy | `avx2_lowering_strategy` `=` $avx2_lowering_strategy ) attr-dict"
)]
pub struct ApplyLowerTransposePatternsOp {
    #[attr(int = "i32", default = "eltwise")]
    pub lowering_strategy: VectorTransposeLowering,
    #[attr(default = "false")]
    pub avx2_lowering_strategy: Option<Attribute<'static>>,
}
