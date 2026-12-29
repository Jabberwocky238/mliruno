use crate::mlir;

/// 上游 `TMALoadMode`：`#nvvm.tma_load_mode<tile>`
#[mlir::attr(
    "nvvm.tma_load_mode",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TMALoadMode {
    tile,
    im2col,
    im2col_w,
    im2col_w_128,
    tile_gather4,
}
