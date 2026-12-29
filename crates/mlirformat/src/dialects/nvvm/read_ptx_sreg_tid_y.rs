use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "nvvm.read.ptx.sreg.tid.y",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(I32(res), Pure)
)]
pub struct ThreadIdYOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
