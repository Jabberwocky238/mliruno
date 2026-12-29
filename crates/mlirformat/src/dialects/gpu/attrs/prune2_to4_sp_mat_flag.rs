use crate::mlir;

/// 2:4 稀疏化的方式
#[mlir::attr(
    "gpu.prune_2to4_spmat_flag",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Prune2To4SpMatFlag {
    NONE,
    PRUNE_ONLY,
    PRUNE_AND_CHECK,
}
