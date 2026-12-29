use crate::mlir;

/// 上游 `MMAIntOverflow`：`#nvvm.mma_int_overflow<satfinite>`
#[mlir::attr(
    "nvvm.mma_int_overflow",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAIntOverflow {
    satfinite = 1,
    wrapped = 0,
}
