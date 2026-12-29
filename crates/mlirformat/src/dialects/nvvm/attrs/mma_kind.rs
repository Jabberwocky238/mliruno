use crate::mlir;

/// 上游 `MMAKind`：`#nvvm.mma_kind<f8f6f4>`
#[mlir::attr(
    "nvvm.mma_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAKind {
    f8f6f4,
}
