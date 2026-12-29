use super::*;

use mlircontext::Attr;

#[mlir::op(
    "transform.apply_patterns.vector.lower_transpose",
    format = "oilist ( `lowering_strategy` `=` $lowering_strategy | `avx2_lowering_strategy` `=` $avx2_lowering_strategy ) attr-dict",
    traits(BoolAttr(avx2_lowering_strategy))
)]
pub struct ApplyLowerTransposePatternsOp {
    #[attr(default = "eltwise")]
    pub lowering_strategy: VectorTransposeLowering,
    #[attr(default = "false")]
    pub avx2_lowering_strategy: Option<Attr>,
}
