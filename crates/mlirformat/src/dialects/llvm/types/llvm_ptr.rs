use crate::mlir;

/// `!llvm.ptr` / `!llvm.ptr<N>`
#[mlir::ty(
    "llvm.ptr",
    format = "(`<` $space^ `>`)?"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LlvmPtr {
    /// 地址空间；没写为 0
    #[param(default)]
    pub space: u32,
}
