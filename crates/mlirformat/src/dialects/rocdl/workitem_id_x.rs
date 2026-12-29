use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "rocdl.workitem.id.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct ThreadIdXOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
