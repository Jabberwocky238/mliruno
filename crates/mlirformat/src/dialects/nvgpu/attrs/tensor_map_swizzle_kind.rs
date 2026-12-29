use crate::mlir;

/// 上游 `TensorMapSwizzleKind`：`#nvgpu<swizzle none>`
#[mlir::attr(
    "nvgpu.swizzle",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensorMapSwizzleKind {
    none,
    swizzle_32b,
    swizzle_64b,
    swizzle_128b,
}
