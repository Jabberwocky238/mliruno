use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.nclusterid.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct ClusterDimZOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
