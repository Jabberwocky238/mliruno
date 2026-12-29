

use crate::mlir;
use crate::dialects::xegpu::MemorySpace;

/// `#xegpu.block_tdesc_attr<array_length = 2 : i64>`；各项等于缺省值时不写
#[mlir::attr(
    "xegpu.block_tdesc_attr",
    format = "`<` struct($memory_space, array_length = typed_int($array_length), $boundary_check) `>`"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockTensorDesc {
    #[param(default = MemorySpace::global, word)]
    pub memory_space: MemorySpace,
    #[param(default = 1)]
    pub array_length: i64,
    #[param(default = true)]
    pub boundary_check: bool,
}

impl Default for BlockTensorDesc {
    fn default() -> Self {
        Self { memory_space: MemorySpace::global, array_length: 1, boundary_check: true }
    }
}
