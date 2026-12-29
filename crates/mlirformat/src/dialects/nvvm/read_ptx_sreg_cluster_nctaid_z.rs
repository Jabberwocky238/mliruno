use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.cluster.nctaid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct ClusterDimBlocksZOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
