use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.nctaid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct ClusterDimBlocksYOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
