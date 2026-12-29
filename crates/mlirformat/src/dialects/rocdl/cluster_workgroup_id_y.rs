use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "rocdl.cluster.workgroup.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct ClusterWorkgroupIdYOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
