use crate::mlir;

/// 上游 `SaturationMode`：`#nvvm.sat_mode<none>`
#[mlir::attr(
    "nvvm.sat_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SaturationMode {
    none,
    satfinite,
    sat,
}
