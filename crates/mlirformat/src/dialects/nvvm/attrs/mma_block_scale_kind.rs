use crate::mlir;

/// 上游 `MMABlockScaleKind`：`#nvvm.block_scale_kind<mxf8f6f4>`
#[mlir::attr(
    "nvvm.block_scale_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMABlockScaleKind {
    mxf8f6f4,
    mxf4,
    mxf4nvf4,
}
