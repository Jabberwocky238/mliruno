use crate::mlir;

/// `ldmatrix` / `stmatrix` 的形状 `m x n`
#[mlir::attr(
    "nvvm.ld_st_matrix_shape",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct LdStMatrixShape {
    pub m: i64,
    pub n: i64,
}
