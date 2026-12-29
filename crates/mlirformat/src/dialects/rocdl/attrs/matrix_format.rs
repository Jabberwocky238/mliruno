use crate::mlir;

/// 上游 `MatrixFormat`：`#rocdl<matrix_format fp8_e4m3>`
#[mlir::attr(
    "rocdl.matrix_format",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MatrixFormat {
    fp8_e4m3,
    fp8_e5m2,
    fp6_e2m3,
    fp6_e3m2,
    fp4_e2m1,
}
