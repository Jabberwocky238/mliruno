use crate::mlir;

/// 上游 `TileSliceLayout`：`#arm.sme.layout<horizontal>`
#[mlir::attr(
    "arm.sme.layout",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TileSliceLayout {
    horizontal,
    vertical,
}
