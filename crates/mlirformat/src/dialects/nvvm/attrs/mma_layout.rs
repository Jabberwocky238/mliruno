use crate::mlir;

/// 上游 `MMALayout`：`#nvvm.mma_layout<row>`
#[mlir::attr(
    "nvvm.mma_layout",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMALayout {
    row,
    col,
}
