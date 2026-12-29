//! nvgpu 方言（按上游 NVGPUOps.td 由 scripts/port/td_dialect.py 生成，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Context, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::{RcpRoundingMode, TensorMapInterleaveKind, TensorMapL2PromoKind, TensorMapOOBKind, TensorMapSwizzleKind};
mod types;
pub use types::{DeviceAsyncTokenType, MBarrierGroupType, MBarrierTokenType, TensorMapDescriptorType, WarpgroupAccumulatorType, WarpgroupMatrixDescriptorType};


#[mlir::dialect(
    "nvgpu",
    types(
        DeviceAsyncTokenType,
        MBarrierGroupType,
        MBarrierTokenType,
        TensorMapDescriptorType,
        WarpgroupAccumulatorType,
        WarpgroupMatrixDescriptorType
    ),
    attrs(
        RcpRoundingMode,
        TensorMapInterleaveKind,
        TensorMapL2PromoKind,
        TensorMapOOBKind,
        TensorMapSwizzleKind
    )
)]
pub struct NvgpuDialect;

impl NvgpuDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Nvgpu)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<DeviceAsyncCopyOp>();
        d.register_op::<DeviceAsyncCreateGroupOp>();
        d.register_op::<DeviceAsyncWaitOp>();
        d.register_op::<ExtfOp>();
        d.register_op::<LdMatrixOp>();
        d.register_op::<MBarrierArriveExpectTxOp>();
        d.register_op::<MBarrierArriveNoCompleteOp>();
        d.register_op::<MBarrierArriveOp>();
        d.register_op::<MBarrierCreateOp>();
        d.register_op::<MBarrierGetOp>();
        d.register_op::<MBarrierInitOp>();
        d.register_op::<MBarrierTestWaitOp>();
        d.register_op::<MBarrierTryWaitParityOp>();
        d.register_op::<MmaSparseSyncOp>();
        d.register_op::<MmaSyncOp>();
        d.register_op::<RcpOp>();
        d.register_op::<TmaAsyncLoadOp>();
        d.register_op::<TmaAsyncStoreOp>();
        d.register_op::<TmaCreateDescriptorOp>();
        d.register_op::<TmaFenceOp>();
        d.register_op::<TmaPrefetchOp>();
        d.register_op::<TruncfOp>();
        d.register_op::<WarpgroupGenerateDescriptorOp>();
        d.register_op::<WarpgroupMmaInitAccumulatorOp>();
        d.register_op::<WarpgroupMmaOp>();
        d.register_op::<WarpgroupMmaStoreOp>();
        d
    }
}

mod device_async_copy;
mod device_async_create_group;
mod device_async_wait;
mod extf;
mod ldmatrix;
mod mbarrier_arrive_expect_tx;
mod mbarrier_arrive_nocomplete;
mod mbarrier_arrive;
mod mbarrier_create;
mod mbarrier_get;
mod mbarrier_init;
mod mbarrier_test_wait;
mod mbarrier_try_wait_parity;
mod mma_sp_sync;
mod mma_sync;
mod rcp;
mod tma_async_load;
mod tma_async_store;
mod tma_create_descriptor;
mod tma_fence_descriptor;
mod tma_prefetch_descriptor;
mod truncf;
mod warpgroup_generate_descriptor;
mod warpgroup_mma_init_accumulator;
mod warpgroup_mma;
mod warpgroup_mma_store;

use crate::traits::{DeviceAsyncCopy, MmaSparseSync, NVGPU_DeviceAsyncToken, NVGPU_FloatLike, NVGPU_MBarrierGroup, NVGPU_MBarrierToken, NvgpuSatMode, NVGPU_TensorMapDescriptor, NvgpuExtf, NvgpuLdMatrix, NvgpuMmaSync, NvgpuTruncf, Rcp, SameAbElement, TmaAsync, TmaCreateDescriptor, WarpgroupGenerateDescriptor, WarpgroupMma, WarpgroupMmaInitAccumulator, WarpgroupMmaStore};
pub use device_async_copy::DeviceAsyncCopyOp;
pub use device_async_create_group::DeviceAsyncCreateGroupOp;
pub use device_async_wait::DeviceAsyncWaitOp;
pub use extf::ExtfOp;
pub use ldmatrix::LdMatrixOp;
pub use mbarrier_arrive_expect_tx::MBarrierArriveExpectTxOp;
pub use mbarrier_arrive_nocomplete::MBarrierArriveNoCompleteOp;
pub use mbarrier_arrive::MBarrierArriveOp;
pub use mbarrier_create::MBarrierCreateOp;
pub use mbarrier_get::MBarrierGetOp;
pub use mbarrier_init::MBarrierInitOp;
pub use mbarrier_test_wait::MBarrierTestWaitOp;
pub use mbarrier_try_wait_parity::MBarrierTryWaitParityOp;
pub use mma_sp_sync::MmaSparseSyncOp;
pub use mma_sync::MmaSyncOp;
pub use rcp::RcpOp;
pub use tma_async_load::TmaAsyncLoadOp;
pub use tma_async_store::TmaAsyncStoreOp;
pub use tma_create_descriptor::TmaCreateDescriptorOp;
pub use tma_fence_descriptor::TmaFenceOp;
pub use tma_prefetch_descriptor::TmaPrefetchOp;
pub use truncf::TruncfOp;
pub use warpgroup_generate_descriptor::WarpgroupGenerateDescriptorOp;
pub use warpgroup_mma_init_accumulator::WarpgroupMmaInitAccumulatorOp;
pub use warpgroup_mma::WarpgroupMmaOp;
pub use warpgroup_mma_store::WarpgroupMmaStoreOp;

#[cfg(test)]
mod test_verify;
