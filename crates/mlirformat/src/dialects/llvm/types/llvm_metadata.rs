use crate::mlir;

/// `!llvm.metadata`
#[mlir::ty("llvm.metadata")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmMetadata;
