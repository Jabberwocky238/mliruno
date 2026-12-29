use crate::mlir;

/// `!llvm.ppc_fp128`
#[mlir::ty(
    "llvm.ppc_fp128",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmPpcFp128;
