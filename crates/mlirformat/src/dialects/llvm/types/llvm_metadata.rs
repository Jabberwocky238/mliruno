use crate::mlir;

/// `!llvm.metadata`
#[mlir::ty(
    "llvm.metadata",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmMetadata;
