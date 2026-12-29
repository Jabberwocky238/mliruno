use crate::mlir;

/// 上游 `WGMMAScaleOut`：`#nvvm.wgmma_scale_out<zero>`
#[mlir::attr(
    "nvvm.wgmma_scale_out",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum WGMMAScaleOut {
    zero,
    one,
}
