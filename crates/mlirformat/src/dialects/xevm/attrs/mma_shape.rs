use crate::mlir;

/// 矩阵乘的形状 `m x n x k`
#[mlir::attr(
    "xevm.mma_shape",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MMAShape {
    pub m: i64,
    pub n: i64,
    pub k: i64,
}
