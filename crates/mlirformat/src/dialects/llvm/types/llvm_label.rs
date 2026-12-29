use crate::mlir;

/// `!llvm.label`
#[mlir::ty(
    "llvm.label",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmLabel;
