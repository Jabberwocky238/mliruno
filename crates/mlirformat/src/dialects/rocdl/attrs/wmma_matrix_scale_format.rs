use crate::mlir;

/// 上游 `WMMAMatrixScaleFormat`：`#rocdl<wmma_matrix_scale_format e8>`
#[mlir::attr(
    "rocdl.wmma_matrix_scale_format",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WMMAMatrixScaleFormat {
    e8,
    e5m3,
    e4m3,
}
