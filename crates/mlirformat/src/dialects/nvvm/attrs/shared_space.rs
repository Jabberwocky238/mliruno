use crate::mlir;

/// 上游 `SharedSpace`：`#nvvm.shared_space<cta>`
#[mlir::attr(
    "nvvm.shared_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum SharedSpace {
    cta,
    cluster,
}
