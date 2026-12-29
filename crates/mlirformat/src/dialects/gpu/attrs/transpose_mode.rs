use crate::mlir;

/// 稀疏矩阵的转置
#[mlir::attr(
    "gpu.mat_transpose_mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TransposeMode {
    NON_TRANSPOSE,
    TRANSPOSE,
    CONJUGATE_TRANSPOSE,
}
