use crate::mlir;

/// 上游 `Tcgen05MMABlockScale`：`#nvvm.tcgen05_mma_block_scale<default>`
#[mlir::attr(
    "nvvm.tcgen05_mma_block_scale",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05MMABlockScale {
    default,
    block16,
    block32,
}
