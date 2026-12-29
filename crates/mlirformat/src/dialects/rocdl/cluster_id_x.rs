use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "rocdl.cluster.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct ClusterIdXOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
