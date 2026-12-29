use crate::mlir;
use crate::dialects::llvm::ModRefInfo;

/// 函数对各类内存的访问
#[mlir::attr(
    "llvm.memory_effects",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MemoryEffects {
    pub other: ModRefInfo,
    pub argMem: ModRefInfo,
    pub inaccessibleMem: ModRefInfo,
    pub errnoMem: ModRefInfo,
    pub targetMem0: ModRefInfo,
    pub targetMem1: ModRefInfo,
}
