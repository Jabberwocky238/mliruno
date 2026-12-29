use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "rocdl.workgroup.id.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct BlockIdYOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
