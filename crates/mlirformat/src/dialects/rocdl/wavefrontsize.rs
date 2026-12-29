use crate::dialects::llvm::ConstantRange;
use super::*;

#[mlir::op(
    "rocdl.wavefrontsize",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    traits(Pure, LLVM_Type(res))
)]
pub struct WavefrontSizeOp {
    pub range: Option<ConstantRange>,
    pub res: Ty,
}
