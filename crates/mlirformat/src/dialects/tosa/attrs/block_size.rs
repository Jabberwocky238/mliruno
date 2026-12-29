use crate::mlir;

/// 块缩放格式的块大小（`#tosa.block_size<BLOCK_SIZE_32>`）
#[mlir::attr(
    "tosa.block_size",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum BlockSize {
    BLOCK_SIZE_1 = 1,
    BLOCK_SIZE_32 = 32,
}
