use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.tid.x",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct ThreadIdXOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
