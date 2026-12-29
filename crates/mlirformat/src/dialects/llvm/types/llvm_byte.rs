use crate::mlir;

/// `!llvm.byte<8>`
#[mlir::ty(
    "llvm.byte",
    format = "`<` $width `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlvmByte {
    pub width: u32,
}
