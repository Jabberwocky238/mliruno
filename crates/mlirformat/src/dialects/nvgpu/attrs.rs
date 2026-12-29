//! nvgpu 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

use crate::mlir;

/// 上游 `RcpRoundingMode`：`#nvgpu<rcp_rounding_mode approx>`
#[mlir::attr(
    "nvgpu.rcp_rounding_mode",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum RcpRoundingMode {
    approx,
    rn,
    rz,
    rm,
    rp,
}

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

/// 上游 `TensorMapL2PromoKind`：`#nvgpu<l2promo none>`
#[mlir::attr(
    "nvgpu.l2promo",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensorMapL2PromoKind {
    none,
    l2promo_64b,
    l2promo_128b,
    l2promo_256b,
}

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
