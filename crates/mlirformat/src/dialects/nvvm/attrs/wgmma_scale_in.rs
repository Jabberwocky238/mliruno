use crate::mlir;

/// 上游 `WGMMAScaleIn`：`#nvvm.wgmma_scale_in<one>`
#[mlir::attr(
    "nvvm.wgmma_scale_in",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WGMMAScaleIn {
    one = 1,
    neg = -1,
}
