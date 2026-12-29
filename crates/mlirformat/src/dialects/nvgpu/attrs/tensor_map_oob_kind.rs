use crate::mlir;

/// 上游 `TensorMapOOBKind`：`#nvgpu<oob zero>`
#[mlir::attr(
    "nvgpu.oob",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensorMapOOBKind {
    zero,
    nan,
}
