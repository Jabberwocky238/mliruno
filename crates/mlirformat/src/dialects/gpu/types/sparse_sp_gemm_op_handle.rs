use crate::mlir;

/// SpGEMM 运算句柄
#[mlir::ty(
    "gpu.sparse.spgemmop_handle",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SparseSpGEMMOpHandle;
