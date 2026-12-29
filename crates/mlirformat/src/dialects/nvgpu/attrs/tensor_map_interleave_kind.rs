use crate::mlir;

/// 上游 `TensorMapInterleaveKind`：`#nvgpu<interleave none>`
#[mlir::attr(
    "nvgpu.interleave",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensorMapInterleaveKind {
    none,
    interleave_16b,
    interleave_32b,
}
