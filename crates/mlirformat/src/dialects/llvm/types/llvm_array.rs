
use mlircontext::Ty;

use crate::mlir;

/// `!llvm.array<len x elem>`
#[mlir::ty(
    "llvm.array",
    format = "`<` $len `x` llvm_type($elem) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmArray {
    pub len: u64,
    pub elem: Ty,
}
