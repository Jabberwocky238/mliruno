use crate::mlir;

/// 上游 `MMAFrag`：`#nvvm.mma_frag<a>`
#[mlir::attr(
    "nvvm.mma_frag",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MMAFrag {
    a,
    b,
    c,
}
