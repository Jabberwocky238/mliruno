use crate::mlir;

/// 上游 `ScaleVecSize`：`#nvvm.scale_vec_size<x1>`
#[mlir::attr(
    "nvvm.scale_vec_size",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ScaleVecSize {
    x1,
    x2,
    x4,
}
