use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "rocdl.workgroup.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct BlockIdXOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
