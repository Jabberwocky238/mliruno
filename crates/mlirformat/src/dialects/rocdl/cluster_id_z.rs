use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "rocdl.cluster.id.z",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct ClusterIdZOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
