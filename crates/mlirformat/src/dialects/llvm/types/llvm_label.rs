use crate::mlir;

/// `!llvm.label`
#[mlir::ty("llvm.label")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmLabel;
