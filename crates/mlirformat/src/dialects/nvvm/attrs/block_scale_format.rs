use crate::mlir;

/// 上游 `BlockScaleFormat`：`#nvvm.block_scale_format<ue8m0>`
#[mlir::attr(
    "nvvm.block_scale_format",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BlockScaleFormat {
    ue8m0,
    ue4m3,
}
