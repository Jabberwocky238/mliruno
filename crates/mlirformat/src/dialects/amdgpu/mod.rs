//! amdgpu 方言（按上游 AMDGPU.td 由 scripts/port/td_dialect.py 生成，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Context, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::{AddressSpace, CacheScope, DPPPerm, LoadTemporalHint};

mod types;
pub use types::{DsBarrierStateType, TDMBaseType, TDMDescriptorType, TDMGatherBaseType};

#[mlir::dialect(
    "amdgpu",
    types(
        DsBarrierStateType,
        TDMBaseType,
        TDMDescriptorType,
        TDMGatherBaseType
    ),
    attrs(
        AddressSpace,
        CacheScope,
        DPPPerm,
        LoadTemporalHint
    )
)]
pub struct AmdgpuDialect;

impl AmdgpuDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Amdgpu)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<DPPOp>();
        d.register_op::<DotOp>();
        d.register_op::<DsAsyncBarrierArriveOp>();
        d.register_op::<DsBarrierArriveOp>();
        d.register_op::<DsBarrierInitOp>();
        d.register_op::<DsBarrierPollStateOp>();
        d.register_op::<DsBarrierStateInitCountOp>();
        d.register_op::<DsBarrierStatePendingCountOp>();
        d.register_op::<DsBarrierStatePhaseOp>();
        d.register_op::<DsBarrierStatePhaseParityOp>();
        d.register_op::<ExtPackedFp8Op>();
        d.register_op::<FatRawBufferCastOp>();
        d.register_op::<GatherToLDSOp>();
        d.register_op::<GlobalLoadAsyncToLDSOp>();
        d.register_op::<GlobalPrefetchOp>();
        d.register_op::<GlobalTransposeLoadOp>();
        d.register_op::<LDSBarrierOp>();
        d.register_op::<MFMAOp>();
        d.register_op::<MakeDmaBaseOp>();
        d.register_op::<MakeDmaDescriptorOp>();
        d.register_op::<MakeGatherDmaBaseOp>();
        d.register_op::<MakeGatherDmaDescriptorOp>();
        d.register_op::<MemoryCounterWaitOp>();
        d.register_op::<PackedScaledTruncOp>();
        d.register_op::<PackedStochRoundFp8Op>();
        d.register_op::<PackedTrunc2xFp8Op>();
        d.register_op::<PermlaneSwapOp>();
        d.register_op::<PermlaneVarOp>();
        d.register_op::<RawBufferAtomicCmpswapOp>();
        d.register_op::<RawBufferAtomicFaddOp>();
        d.register_op::<RawBufferAtomicFmaxOp>();
        d.register_op::<RawBufferAtomicSmaxOp>();
        d.register_op::<RawBufferAtomicUminOp>();
        d.register_op::<RawBufferLoadOp>();
        d.register_op::<RawBufferStoreOp>();
        d.register_op::<ScaledExtPackedMatrixOp>();
        d.register_op::<ScaledExtPackedOp>();
        d.register_op::<ScaledMFMAOp>();
        d.register_op::<ScaledWMMAOp>();
        d.register_op::<SchedBarrierOp>();
        d.register_op::<SparseMFMAOp>();
        d.register_op::<SparseWMMAOp>();
        d.register_op::<SwizzleBitModeOp>();
        d.register_op::<TensorLoadToLDSOp>();
        d.register_op::<TensorStoreFromLDSOp>();
        d.register_op::<TransposeLoadOp>();
        d.register_op::<WMMAOp>();
        d
    }
}

mod dpp;
mod dot;
mod ds_async_barrier_arrive;
mod ds_barrier_arrive;
mod ds_barrier_init;
mod ds_barrier_poll_state;
mod ds_barrier_state_init_count;
mod ds_barrier_state_pending_count;
mod ds_barrier_state_phase;
mod ds_barrier_state_phase_parity;
mod ext_packed_fp8;
mod fat_raw_buffer_cast;
mod gather_to_lds;
mod global_load_async_to_lds;
mod global_prefetch;
mod global_transpose_load;
mod lds_barrier;
mod mfma;
mod make_dma_base;
mod make_dma_descriptor;
mod make_gather_dma_base;
mod make_gather_dma_descriptor;
mod memory_counter_wait;
mod packed_scaled_trunc;
mod packed_stoch_round_fp8;
mod packed_trunc_2xfp8;
mod permlane_swap;
mod permlane_var;
mod raw_buffer_atomic_cmpswap;
mod raw_buffer_atomic_fadd;
mod raw_buffer_atomic_fmax;
mod raw_buffer_atomic_smax;
mod raw_buffer_atomic_umin;
mod raw_buffer_load;
mod raw_buffer_store;
mod scaled_ext_packed_matrix;
mod scaled_ext_packed;
mod scaled_mfma;
mod scaled_wmma;
mod sched_barrier;
mod sparse_mfma;
mod sparse_wmma;
mod swizzle_bitmode;
mod tensor_load_to_lds;
mod tensor_store_from_lds;
mod transpose_load;
mod wmma;

pub use dpp::DPPOp;
pub use dot::DotOp;
pub use ds_async_barrier_arrive::DsAsyncBarrierArriveOp;
pub use ds_barrier_arrive::DsBarrierArriveOp;
pub use ds_barrier_init::DsBarrierInitOp;
pub use ds_barrier_poll_state::DsBarrierPollStateOp;
pub use ds_barrier_state_init_count::DsBarrierStateInitCountOp;
pub use ds_barrier_state_pending_count::DsBarrierStatePendingCountOp;
pub use ds_barrier_state_phase::DsBarrierStatePhaseOp;
pub use ds_barrier_state_phase_parity::DsBarrierStatePhaseParityOp;
pub use ext_packed_fp8::ExtPackedFp8Op;
pub use fat_raw_buffer_cast::FatRawBufferCastOp;
pub use gather_to_lds::GatherToLDSOp;
pub use global_load_async_to_lds::GlobalLoadAsyncToLDSOp;
pub use global_prefetch::GlobalPrefetchOp;
pub use global_transpose_load::GlobalTransposeLoadOp;
pub use lds_barrier::LDSBarrierOp;
pub use mfma::MFMAOp;
pub use make_dma_base::MakeDmaBaseOp;
pub use make_dma_descriptor::MakeDmaDescriptorOp;
pub use make_gather_dma_base::MakeGatherDmaBaseOp;
pub use make_gather_dma_descriptor::MakeGatherDmaDescriptorOp;
pub use memory_counter_wait::MemoryCounterWaitOp;
pub use packed_scaled_trunc::PackedScaledTruncOp;
pub use packed_stoch_round_fp8::PackedStochRoundFp8Op;
pub use packed_trunc_2xfp8::PackedTrunc2xFp8Op;
pub use permlane_swap::PermlaneSwapOp;
pub use permlane_var::PermlaneVarOp;
pub use raw_buffer_atomic_cmpswap::RawBufferAtomicCmpswapOp;
pub use raw_buffer_atomic_fadd::RawBufferAtomicFaddOp;
pub use raw_buffer_atomic_fmax::RawBufferAtomicFmaxOp;
pub use raw_buffer_atomic_smax::RawBufferAtomicSmaxOp;
pub use raw_buffer_atomic_umin::RawBufferAtomicUminOp;
pub use raw_buffer_load::RawBufferLoadOp;
pub use raw_buffer_store::RawBufferStoreOp;
pub use scaled_ext_packed_matrix::ScaledExtPackedMatrixOp;
pub use scaled_ext_packed::ScaledExtPackedOp;
pub use scaled_mfma::ScaledMFMAOp;
pub use scaled_wmma::ScaledWMMAOp;
pub use sched_barrier::SchedBarrierOp;
pub use sparse_mfma::SparseMFMAOp;
pub use sparse_wmma::SparseWMMAOp;
pub use swizzle_bitmode::SwizzleBitModeOp;
pub use tensor_load_to_lds::TensorLoadToLDSOp;
pub use tensor_store_from_lds::TensorStoreFromLDSOp;
pub use transpose_load::TransposeLoadOp;
pub use wmma::WMMAOp;

use crate::traits::{AMDGPU_DsBarrierStateType, AMDGPU_IntOrFloatOr1DVectorWidthLeq64, AMDGPU_TDMBaseType, AMDGPU_TDMDescriptorType, AMDGPU_TDMGatherBaseType, AnyIntegerOrFloatOr1DVector, DmaBase, DmaDescriptor, Dot, Dpp, DsBarrier, ExistingMatches, FatRawBufferCast, GatherDmaDescriptor, GatherToLds, GlobalLoadAsyncToLds, GlobalPrefetch, GlobalTransposeLoad, Mfma, PermlaneSwap, RawBuffer, ScaledExtPackedMatrix, ScaledWmma, SparseMfma, SparseWmma, TransposeLoad, VectorOfMinMaxLengthAndType, Wmma};
#[allow(unused_imports)]
#[cfg(test)]
mod test_verify;
