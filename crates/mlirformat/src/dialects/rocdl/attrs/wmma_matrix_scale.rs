use crate::mlir;

/// 上游 `WMMAMatrixScale`：`#rocdl<wmma_matrix_scale row0>`
#[mlir::attr(
    "rocdl.wmma_matrix_scale",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WMMAMatrixScale {
    row0,
    row1,
}
