use crate::mlir;

/// `rescale` / `apply_scale` 的舍入方式（`#tosa.rounding_mode<DOUBLE_ROUND>`）
#[mlir::attr(
    "tosa.rounding_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum RoundingMode {
    SINGLE_ROUND = 1,
    INEXACT_ROUND = 2,
    DOUBLE_ROUND = 3,
}
