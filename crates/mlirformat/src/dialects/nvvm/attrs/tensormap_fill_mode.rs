use crate::mlir;

/// 上游 `TensormapFillMode`：`#nvvm.tensormap_fill_mode<zero>`
#[mlir::attr(
    "nvvm.tensormap_fill_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapFillMode {
    zero,
    oob_nan,
}
