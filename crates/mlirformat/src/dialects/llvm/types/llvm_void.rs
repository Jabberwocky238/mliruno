use crate::mlir;

/// `!llvm.void`
#[mlir::ty("llvm.void")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmVoid;
