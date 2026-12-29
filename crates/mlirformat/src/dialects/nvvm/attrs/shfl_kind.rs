use crate::mlir;

/// 上游 `ShflKind`：`#nvvm<shfl_kind bfly>`
#[mlir::attr(
    "nvvm.shfl_kind",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ShflKind {
    bfly,
    up,
    down,
    idx,
}
