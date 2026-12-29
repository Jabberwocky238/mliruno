use mlircontext::Attr;

use crate::mlir;

/// 可伸缩向量的 `vscale` 的范围
#[mlir::attr(
    "llvm.vscale_range",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct VScaleRange {
    pub minRange: Attr,
    pub maxRange: Attr,
}
