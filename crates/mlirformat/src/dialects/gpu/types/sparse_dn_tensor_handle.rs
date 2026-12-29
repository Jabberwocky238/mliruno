use crate::mlir;

/// 稠密张量句柄
#[mlir::ty(
    "gpu.sparse.dntensor_handle",
    format = ""
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SparseDnTensorHandle;
