use crate::mlir;

/// 稀疏矩阵句柄
#[mlir::ty(
    "gpu.sparse.spmat_handle",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SparseSpMatHandle;
