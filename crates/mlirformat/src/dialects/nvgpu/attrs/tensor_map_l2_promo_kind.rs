use crate::mlir;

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
