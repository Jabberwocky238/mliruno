//! nvgpu 方言的类型；参数、写法同上游 ODS。

use mlircontext::{Attr, Ty};

use super::{TensorMapInterleaveKind, TensorMapL2PromoKind, TensorMapOOBKind, TensorMapSwizzleKind};
use crate::mlir;

/// 设备侧异步拷贝的令牌
#[mlir::ty("nvgpu.device.async.token")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeviceAsyncTokenType;

/// 一组 mbarrier
#[mlir::ty(
    "nvgpu.mbarrier.group",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct MBarrierGroupType {
    pub memorySpace: Attr,
    #[param(default = 1)]
    pub num_barriers: u32,
}

/// mbarrier 的阶段令牌
#[mlir::ty("nvgpu.mbarrier.token")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MBarrierTokenType;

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

/// wgmma 的累加器
#[mlir::ty(
    "nvgpu.warpgroup.accumulator",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarpgroupAccumulatorType {
    pub fragmented: Ty,
}

/// wgmma 的矩阵描述符
#[mlir::ty(
    "nvgpu.warpgroup.descriptor",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarpgroupMatrixDescriptorType {
    pub tensor: Ty,
}
