use mlircontext::Ty;

use crate::mlir;
use crate::dialects::nvgpu::{TensorMapInterleaveKind, TensorMapL2PromoKind, TensorMapOOBKind, TensorMapSwizzleKind};

/// 张量映射描述符
#[mlir::ty(
    "nvgpu.tensormap.descriptor",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TensorMapDescriptorType {
    pub tensor: Ty,
    #[param(word)]
    pub swizzle: TensorMapSwizzleKind,
    #[param(word)]
    pub l2promo: TensorMapL2PromoKind,
    #[param(word)]
    pub oob: TensorMapOOBKind,
    #[param(word)]
    pub interleave: TensorMapInterleaveKind,
}
