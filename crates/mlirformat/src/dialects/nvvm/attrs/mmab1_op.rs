use crate::mlir;

/// 上游 `MMAB1Op`：`#nvvm.mma_b1op<none>`
#[mlir::attr(
    "nvvm.mma_b1op",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAB1Op {
    none,
    xor_popc,
    and_popc,
}
