use crate::mlir;

/// 上游 `TMAStoreMode`：`#nvvm.tma_store_mode<tile>`
#[mlir::attr(
    "nvvm.tma_store_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TMAStoreMode {
    tile,
    im2col,
    tile_scatter4,
}
