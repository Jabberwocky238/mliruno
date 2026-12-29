use crate::mlir;

/// `!llvm.x86_amx`
#[mlir::ty(
    "llvm.x86_amx",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmX86Amx;
