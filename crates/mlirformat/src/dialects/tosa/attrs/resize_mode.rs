use crate::mlir;

/// `resize` 的插值方式（`#tosa.resize_mode<BILINEAR>`）
#[mlir::attr(
    "tosa.resize_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum ResizeMode {
    NEAREST_NEIGHBOR = 1,
    BILINEAR = 2,
}
