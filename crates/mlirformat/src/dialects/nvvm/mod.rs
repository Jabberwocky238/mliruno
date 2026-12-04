//! The `nvvm` dialect, as upstream's `NVVMOps.td`, `LLVMTypes.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op::by_hand;
use crate::op::named;
use crate::op::prop;
use crate::op::split;
use crate::op::visible;
use crate::Attribute;
use crate::FunctionType;
use crate::NamedAttr;
use crate::ir::Operation;
use crate::op::Template;
use crate::Type;
use crate::nvvm;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::ValueId;
use alloc::format;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::mlir;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;

mod _syntax;
mod _verify;
pub(crate) use _verify::Nvvm as Rules;
pub use _syntax::*;
mod addf;
pub use addf::*;
mod bar_warp_sync;
pub use bar_warp_sync::*;
mod barrier;
pub use barrier::*;
mod barrier_arrive;
pub use barrier_arrive::*;
mod barrier_reduction;
pub use barrier_reduction::*;
mod breakpoint;
pub use breakpoint::*;
mod cluster_arrive;
pub use cluster_arrive::*;
mod cluster_arrive_relaxed;
pub use cluster_arrive_relaxed::*;
mod cluster_wait;
pub use cluster_wait::*;
mod clusterlaunchcontrol_query_cancel;
pub use clusterlaunchcontrol_query_cancel::*;
mod clusterlaunchcontrol_try_cancel;
pub use clusterlaunchcontrol_try_cancel::*;
mod convert_bf16x2_to_f4x2;
pub use convert_bf16x2_to_f4x2::*;
mod convert_bf16x2_to_f6x2;
pub use convert_bf16x2_to_f6x2::*;
mod convert_bf16x2_to_f8x2;
pub use convert_bf16x2_to_f8x2::*;
mod convert_bf16x2_to_s2f6x2;
pub use convert_bf16x2_to_s2f6x2::*;
mod convert_f16x2_to_f4x2;
pub use convert_f16x2_to_f4x2::*;
mod convert_f16x2_to_f6x2;
pub use convert_f16x2_to_f6x2::*;
mod convert_f16x2_to_f8x2;
pub use convert_f16x2_to_f8x2::*;
mod convert_f32x2_to_bf16x2;
pub use convert_f32x2_to_bf16x2::*;
mod convert_f32x2_to_f16x2;
pub use convert_f32x2_to_f16x2::*;
mod convert_f32x2_to_f4x2;
pub use convert_f32x2_to_f4x2::*;
mod convert_f32x2_to_f6x2;
pub use convert_f32x2_to_f6x2::*;
mod convert_f32x2_to_f8x2;
pub use convert_f32x2_to_f8x2::*;
mod convert_f32x2_to_s2f6x2;
pub use convert_f32x2_to_s2f6x2::*;
mod convert_f32x4_to_f4x4;
pub use convert_f32x4_to_f4x4::*;
mod convert_f32x4_to_f6x4;
pub use convert_f32x4_to_f6x4::*;
mod convert_f32x4_to_f8x4;
pub use convert_f32x4_to_f8x4::*;
mod convert_f4x2_to_bf16x2;
pub use convert_f4x2_to_bf16x2::*;
mod convert_f4x2_to_f16x2;
pub use convert_f4x2_to_f16x2::*;
mod convert_f6x2_to_bf16x2;
pub use convert_f6x2_to_bf16x2::*;
mod convert_f6x2_to_f16x2;
pub use convert_f6x2_to_f16x2::*;
mod convert_f8x2_to_bf16x2;
pub use convert_f8x2_to_bf16x2::*;
mod convert_f8x2_to_f16x2;
pub use convert_f8x2_to_f16x2::*;
mod convert_float_to_tf32;
pub use convert_float_to_tf32::*;
mod convert_s2f6x2_to_bf16x2;
pub use convert_s2f6x2_to_bf16x2::*;
mod cos;
pub use cos::*;
mod cp_async_bulk_commit_group;
pub use cp_async_bulk_commit_group::*;
mod cp_async_bulk_global_shared_cta;
pub use cp_async_bulk_global_shared_cta::*;
mod cp_async_bulk_prefetch;
pub use cp_async_bulk_prefetch::*;
mod cp_async_bulk_shared_cluster_global;
pub use cp_async_bulk_shared_cluster_global::*;
mod cp_async_bulk_shared_cluster_shared_cta;
pub use cp_async_bulk_shared_cluster_shared_cta::*;
mod cp_async_bulk_tensor_global_shared_cta;
pub use cp_async_bulk_tensor_global_shared_cta::*;
mod cp_async_bulk_tensor_prefetch;
pub use cp_async_bulk_tensor_prefetch::*;
mod cp_async_bulk_tensor_reduce;
pub use cp_async_bulk_tensor_reduce::*;
mod cp_async_bulk_tensor_shared_cluster_global;
pub use cp_async_bulk_tensor_shared_cluster_global::*;
mod cp_async_bulk_wait_group;
pub use cp_async_bulk_wait_group::*;
mod cp_async_commit_group;
pub use cp_async_commit_group::*;
mod cp_async_mbarrier_arrive;
pub use cp_async_mbarrier_arrive::*;
mod cp_async_shared_global;
pub use cp_async_shared_global::*;
mod cp_async_wait_group;
pub use cp_async_wait_group::*;
mod divf;
pub use divf::*;
mod dot_accumulate_2way;
pub use dot_accumulate_2way::*;
mod dot_accumulate_4way;
pub use dot_accumulate_4way::*;
mod elect_sync;
pub use elect_sync::*;
mod ex2;
pub use ex2::*;
mod exit;
pub use exit::*;
mod fence_mbarrier_init;
pub use fence_mbarrier_init::*;
mod fence_proxy;
pub use fence_proxy::*;
mod fence_proxy_acquire;
pub use fence_proxy_acquire::*;
mod fence_proxy_release;
pub use fence_proxy_release::*;
mod fence_proxy_sync_restrict;
pub use fence_proxy_sync_restrict::*;
mod fence_sc_cluster;
pub use fence_sc_cluster::*;
mod fence_sync_restrict;
pub use fence_sync_restrict::*;
mod fma;
pub use fma::*;
mod griddepcontrol;
pub use griddepcontrol::*;
mod inline_ptx;
pub use inline_ptx::*;
mod ldmatrix;
pub use ldmatrix::*;
mod log2;
pub use log2::*;
mod mapa;
pub use mapa::*;
mod match_sync;
pub use match_sync::*;
mod mbarrier_arrive;
pub use mbarrier_arrive::*;
mod mbarrier_arrive_drop;
pub use mbarrier_arrive_drop::*;
mod mbarrier_arrive_drop_expect_tx;
pub use mbarrier_arrive_drop_expect_tx::*;
mod mbarrier_arrive_drop_nocomplete;
pub use mbarrier_arrive_drop_nocomplete::*;
mod mbarrier_arrive_expect_tx;
pub use mbarrier_arrive_expect_tx::*;
mod mbarrier_arrive_nocomplete;
pub use mbarrier_arrive_nocomplete::*;
mod mbarrier_complete_tx;
pub use mbarrier_complete_tx::*;
mod mbarrier_expect_tx;
pub use mbarrier_expect_tx::*;
mod mbarrier_init;
pub use mbarrier_init::*;
mod mbarrier_inval;
pub use mbarrier_inval::*;
mod mbarrier_test_wait;
pub use mbarrier_test_wait::*;
mod mbarrier_try_wait;
pub use mbarrier_try_wait::*;
mod mbarrier_try_wait_parity;
pub use mbarrier_try_wait_parity::*;
mod memory_barrier;
pub use memory_barrier::*;
mod mma_block_scale;
pub use mma_block_scale::*;
mod mma_sp_block_scale;
pub use mma_sp_block_scale::*;
mod mma_sp_sync;
pub use mma_sp_sync::*;
mod mma_sync;
pub use mma_sync::*;
mod movmatrix;
pub use movmatrix::*;
mod nanosleep;
pub use nanosleep::*;
mod pmevent;
pub use pmevent::*;
mod prefetch;
pub use prefetch::*;
mod prmt;
pub use prmt::*;
mod rcp_approx_ftz_f;
pub use rcp_approx_ftz_f::*;
mod read_ptx_sreg_aggr_smem_size;
pub use read_ptx_sreg_aggr_smem_size::*;
mod read_ptx_sreg_clock;
pub use read_ptx_sreg_clock::*;
mod read_ptx_sreg_clock64;
pub use read_ptx_sreg_clock64::*;
mod read_ptx_sreg_cluster_ctaid_x;
pub use read_ptx_sreg_cluster_ctaid_x::*;
mod read_ptx_sreg_cluster_ctaid_y;
pub use read_ptx_sreg_cluster_ctaid_y::*;
mod read_ptx_sreg_cluster_ctaid_z;
pub use read_ptx_sreg_cluster_ctaid_z::*;
mod read_ptx_sreg_cluster_ctarank;
pub use read_ptx_sreg_cluster_ctarank::*;
mod read_ptx_sreg_cluster_nctaid_x;
pub use read_ptx_sreg_cluster_nctaid_x::*;
mod read_ptx_sreg_cluster_nctaid_y;
pub use read_ptx_sreg_cluster_nctaid_y::*;
mod read_ptx_sreg_cluster_nctaid_z;
pub use read_ptx_sreg_cluster_nctaid_z::*;
mod read_ptx_sreg_cluster_nctarank;
pub use read_ptx_sreg_cluster_nctarank::*;
mod read_ptx_sreg_clusterid_x;
pub use read_ptx_sreg_clusterid_x::*;
mod read_ptx_sreg_clusterid_y;
pub use read_ptx_sreg_clusterid_y::*;
mod read_ptx_sreg_clusterid_z;
pub use read_ptx_sreg_clusterid_z::*;
mod read_ptx_sreg_ctaid_x;
pub use read_ptx_sreg_ctaid_x::*;
mod read_ptx_sreg_ctaid_y;
pub use read_ptx_sreg_ctaid_y::*;
mod read_ptx_sreg_ctaid_z;
pub use read_ptx_sreg_ctaid_z::*;
mod read_ptx_sreg_dynamic_smem_size;
pub use read_ptx_sreg_dynamic_smem_size::*;
mod read_ptx_sreg_envreg0;
pub use read_ptx_sreg_envreg0::*;
mod read_ptx_sreg_envreg1;
pub use read_ptx_sreg_envreg1::*;
mod read_ptx_sreg_envreg10;
pub use read_ptx_sreg_envreg10::*;
mod read_ptx_sreg_envreg11;
pub use read_ptx_sreg_envreg11::*;
mod read_ptx_sreg_envreg12;
pub use read_ptx_sreg_envreg12::*;
mod read_ptx_sreg_envreg13;
pub use read_ptx_sreg_envreg13::*;
mod read_ptx_sreg_envreg14;
pub use read_ptx_sreg_envreg14::*;
mod read_ptx_sreg_envreg15;
pub use read_ptx_sreg_envreg15::*;
mod read_ptx_sreg_envreg16;
pub use read_ptx_sreg_envreg16::*;
mod read_ptx_sreg_envreg17;
pub use read_ptx_sreg_envreg17::*;
mod read_ptx_sreg_envreg18;
pub use read_ptx_sreg_envreg18::*;
mod read_ptx_sreg_envreg19;
pub use read_ptx_sreg_envreg19::*;
mod read_ptx_sreg_envreg2;
pub use read_ptx_sreg_envreg2::*;
mod read_ptx_sreg_envreg20;
pub use read_ptx_sreg_envreg20::*;
mod read_ptx_sreg_envreg21;
pub use read_ptx_sreg_envreg21::*;
mod read_ptx_sreg_envreg22;
pub use read_ptx_sreg_envreg22::*;
mod read_ptx_sreg_envreg23;
pub use read_ptx_sreg_envreg23::*;
mod read_ptx_sreg_envreg24;
pub use read_ptx_sreg_envreg24::*;
mod read_ptx_sreg_envreg25;
pub use read_ptx_sreg_envreg25::*;
mod read_ptx_sreg_envreg26;
pub use read_ptx_sreg_envreg26::*;
mod read_ptx_sreg_envreg27;
pub use read_ptx_sreg_envreg27::*;
mod read_ptx_sreg_envreg28;
pub use read_ptx_sreg_envreg28::*;
mod read_ptx_sreg_envreg29;
pub use read_ptx_sreg_envreg29::*;
mod read_ptx_sreg_envreg3;
pub use read_ptx_sreg_envreg3::*;
mod read_ptx_sreg_envreg30;
pub use read_ptx_sreg_envreg30::*;
mod read_ptx_sreg_envreg31;
pub use read_ptx_sreg_envreg31::*;
mod read_ptx_sreg_envreg4;
pub use read_ptx_sreg_envreg4::*;
mod read_ptx_sreg_envreg5;
pub use read_ptx_sreg_envreg5::*;
mod read_ptx_sreg_envreg6;
pub use read_ptx_sreg_envreg6::*;
mod read_ptx_sreg_envreg7;
pub use read_ptx_sreg_envreg7::*;
mod read_ptx_sreg_envreg8;
pub use read_ptx_sreg_envreg8::*;
mod read_ptx_sreg_envreg9;
pub use read_ptx_sreg_envreg9::*;
mod read_ptx_sreg_globaltimer;
pub use read_ptx_sreg_globaltimer::*;
mod read_ptx_sreg_globaltimer_lo;
pub use read_ptx_sreg_globaltimer_lo::*;
mod read_ptx_sreg_gridid;
pub use read_ptx_sreg_gridid::*;
mod read_ptx_sreg_laneid;
pub use read_ptx_sreg_laneid::*;
mod read_ptx_sreg_lanemask_eq;
pub use read_ptx_sreg_lanemask_eq::*;
mod read_ptx_sreg_lanemask_ge;
pub use read_ptx_sreg_lanemask_ge::*;
mod read_ptx_sreg_lanemask_gt;
pub use read_ptx_sreg_lanemask_gt::*;
mod read_ptx_sreg_lanemask_le;
pub use read_ptx_sreg_lanemask_le::*;
mod read_ptx_sreg_lanemask_lt;
pub use read_ptx_sreg_lanemask_lt::*;
mod read_ptx_sreg_nclusterid_x;
pub use read_ptx_sreg_nclusterid_x::*;
mod read_ptx_sreg_nclusterid_y;
pub use read_ptx_sreg_nclusterid_y::*;
mod read_ptx_sreg_nclusterid_z;
pub use read_ptx_sreg_nclusterid_z::*;
mod read_ptx_sreg_nctaid_x;
pub use read_ptx_sreg_nctaid_x::*;
mod read_ptx_sreg_nctaid_y;
pub use read_ptx_sreg_nctaid_y::*;
mod read_ptx_sreg_nctaid_z;
pub use read_ptx_sreg_nctaid_z::*;
mod read_ptx_sreg_nsmid;
pub use read_ptx_sreg_nsmid::*;
mod read_ptx_sreg_ntid_x;
pub use read_ptx_sreg_ntid_x::*;
mod read_ptx_sreg_ntid_y;
pub use read_ptx_sreg_ntid_y::*;
mod read_ptx_sreg_ntid_z;
pub use read_ptx_sreg_ntid_z::*;
mod read_ptx_sreg_nwarpid;
pub use read_ptx_sreg_nwarpid::*;
mod read_ptx_sreg_smid;
pub use read_ptx_sreg_smid::*;
mod read_ptx_sreg_tid_x;
pub use read_ptx_sreg_tid_x::*;
mod read_ptx_sreg_tid_y;
pub use read_ptx_sreg_tid_y::*;
mod read_ptx_sreg_tid_z;
pub use read_ptx_sreg_tid_z::*;
mod read_ptx_sreg_total_smem_size;
pub use read_ptx_sreg_total_smem_size::*;
mod read_ptx_sreg_warpid;
pub use read_ptx_sreg_warpid::*;
mod read_ptx_sreg_warpsize;
pub use read_ptx_sreg_warpsize::*;
mod redux_sync;
pub use redux_sync::*;
mod rsqrt;
pub use rsqrt::*;
mod setmaxregister;
pub use setmaxregister::*;
mod shfl_sync;
pub use shfl_sync::*;
mod sin;
pub use sin::*;
mod sqrt;
pub use sqrt::*;
mod sqrt_approx;
pub use sqrt_approx::*;
mod st_bulk;
pub use st_bulk::*;
mod stmatrix;
pub use stmatrix::*;
mod subf;
pub use subf::*;
mod tcgen05_alloc;
pub use tcgen05_alloc::*;
mod tcgen05_commit;
pub use tcgen05_commit::*;
mod tcgen05_cp;
pub use tcgen05_cp::*;
mod tcgen05_dealloc;
pub use tcgen05_dealloc::*;
mod tcgen05_fence;
pub use tcgen05_fence::*;
mod tcgen05_ld;
pub use tcgen05_ld::*;
mod tcgen05_ld_red;
pub use tcgen05_ld_red::*;
mod tcgen05_mma;
pub use tcgen05_mma::*;
mod tcgen05_mma_block_scale;
pub use tcgen05_mma_block_scale::*;
mod tcgen05_mma_smem_desc;
pub use tcgen05_mma_smem_desc::*;
mod tcgen05_mma_sp;
pub use tcgen05_mma_sp::*;
mod tcgen05_mma_sp_block_scale;
pub use tcgen05_mma_sp_block_scale::*;
mod tcgen05_mma_ws;
pub use tcgen05_mma_ws::*;
mod tcgen05_mma_ws_sp;
pub use tcgen05_mma_ws_sp::*;
mod tcgen05_relinquish_alloc_permit;
pub use tcgen05_relinquish_alloc_permit::*;
mod tcgen05_shift;
pub use tcgen05_shift::*;
mod tcgen05_st;
pub use tcgen05_st::*;
mod tcgen05_wait;
pub use tcgen05_wait::*;
mod tensormap_replace;
pub use tensormap_replace::*;
mod vote_sync;
pub use vote_sync::*;
mod wgmma_commit_group_sync_aligned;
pub use wgmma_commit_group_sync_aligned::*;
mod wgmma_fence_aligned;
pub use wgmma_fence_aligned::*;
mod wgmma_mma_async;
pub use wgmma_mma_async::*;
mod wgmma_wait_group_sync_aligned;
pub use wgmma_wait_group_sync_aligned::*;
mod wmma_load;
pub use wmma_load::*;
mod wmma_mma;
pub use wmma_mma::*;
mod wmma_store;
pub use wmma_store::*;

/// The `nvvm` dialect.
#[mlircontext::dialect(
    "nvvm",
    ops = [
        AddFOp<'a>,
        AggrSmemSize<'a>,
        BarrierArriveOp<'a>,
        BarrierOp<'a>,
        BarrierReductionOp<'a>,
        BlockDimXOp<'a>,
        BlockDimYOp<'a>,
        BlockDimZOp<'a>,
        BlockIdXOp<'a>,
        BlockIdYOp<'a>,
        BlockIdZOp<'a>,
        BlockInClusterIdXOp<'a>,
        BlockInClusterIdYOp<'a>,
        BlockInClusterIdZOp<'a>,
        Breakpoint<'a>,
        BulkStoreOp<'a>,
        Clock64Op<'a>,
        ClockOp<'a>,
        ClusterArriveOp<'a>,
        ClusterArriveRelaxedOp<'a>,
        ClusterDim<'a>,
        ClusterDimBlocksXOp<'a>,
        ClusterDimBlocksYOp<'a>,
        ClusterDimBlocksZOp<'a>,
        ClusterDimXOp<'a>,
        ClusterDimYOp<'a>,
        ClusterDimZOp<'a>,
        ClusterId<'a>,
        ClusterIdXOp<'a>,
        ClusterIdYOp<'a>,
        ClusterIdZOp<'a>,
        ClusterLaunchControlQueryCancelOp<'a>,
        ClusterLaunchControlTryCancelOp<'a>,
        ClusterWaitOp<'a>,
        ConvertBF16x2ToF4x2Op<'a>,
        ConvertBF16x2ToF6x2Op<'a>,
        ConvertBF16x2ToF8x2Op<'a>,
        ConvertBF16x2ToS2F6x2Op<'a>,
        ConvertF16x2ToF4x2Op<'a>,
        ConvertF16x2ToF6x2Op<'a>,
        ConvertF16x2ToF8x2Op<'a>,
        ConvertF32x2ToBF16x2Op<'a>,
        ConvertF32x2ToF16x2Op<'a>,
        ConvertF32x2ToF4x2Op<'a>,
        ConvertF32x2ToF6x2Op<'a>,
        ConvertF32x2ToF8x2Op<'a>,
        ConvertF32x2ToS2F6x2Op<'a>,
        ConvertF32x4ToF4x4Op<'a>,
        ConvertF32x4ToF6x4Op<'a>,
        ConvertF32x4ToF8x4Op<'a>,
        ConvertF4x2ToBF16x2Op<'a>,
        ConvertF4x2ToF16x2Op<'a>,
        ConvertF6x2ToBF16x2Op<'a>,
        ConvertF6x2ToF16x2Op<'a>,
        ConvertF8x2ToBF16x2Op<'a>,
        ConvertF8x2ToF16x2Op<'a>,
        ConvertFloatToTF32Op<'a>,
        ConvertS2F6x2ToBF16x2Op<'a>,
        CosOp<'a>,
        CpAsyncBulkCommitGroupOp<'a>,
        CpAsyncBulkGlobalToSharedClusterOp<'a>,
        CpAsyncBulkPrefetchOp<'a>,
        CpAsyncBulkSharedCTAToGlobalOp<'a>,
        CpAsyncBulkSharedCTAToSharedClusterOp<'a>,
        CpAsyncBulkTensorGlobalToSharedClusterOp<'a>,
        CpAsyncBulkTensorPrefetchOp<'a>,
        CpAsyncBulkTensorReduceOp<'a>,
        CpAsyncBulkTensorSharedCTAToGlobalOp<'a>,
        CpAsyncBulkWaitGroupOp<'a>,
        CpAsyncCommitGroupOp<'a>,
        CpAsyncMBarrierArriveOp<'a>,
        CpAsyncOp<'a>,
        CpAsyncWaitGroupOp<'a>,
        DivFOp<'a>,
        DotAccumulate2WayOp<'a>,
        DotAccumulate4WayOp<'a>,
        DynamicSmemSize<'a>,
        ElectSyncOp<'a>,
        EnvReg0Op<'a>,
        EnvReg10Op<'a>,
        EnvReg11Op<'a>,
        EnvReg12Op<'a>,
        EnvReg13Op<'a>,
        EnvReg14Op<'a>,
        EnvReg15Op<'a>,
        EnvReg16Op<'a>,
        EnvReg17Op<'a>,
        EnvReg18Op<'a>,
        EnvReg19Op<'a>,
        EnvReg1Op<'a>,
        EnvReg20Op<'a>,
        EnvReg21Op<'a>,
        EnvReg22Op<'a>,
        EnvReg23Op<'a>,
        EnvReg24Op<'a>,
        EnvReg25Op<'a>,
        EnvReg26Op<'a>,
        EnvReg27Op<'a>,
        EnvReg28Op<'a>,
        EnvReg29Op<'a>,
        EnvReg2Op<'a>,
        EnvReg30Op<'a>,
        EnvReg31Op<'a>,
        EnvReg3Op<'a>,
        EnvReg4Op<'a>,
        EnvReg5Op<'a>,
        EnvReg6Op<'a>,
        EnvReg7Op<'a>,
        EnvReg8Op<'a>,
        EnvReg9Op<'a>,
        Ex2Op<'a>,
        Exit<'a>,
        FenceMbarrierInitOp<'a>,
        FenceProxyAcquireOp<'a>,
        FenceProxyOp<'a>,
        FenceProxyReleaseOp<'a>,
        FenceProxySyncRestrictOp<'a>,
        FenceScClusterOp<'a>,
        FenceSyncRestrictOp<'a>,
        FmaOp<'a>,
        GlobalTimerLoOp<'a>,
        GlobalTimerOp<'a>,
        GridDimXOp<'a>,
        GridDimYOp<'a>,
        GridDimZOp<'a>,
        GridIdOp<'a>,
        GriddepcontrolOp<'a>,
        InlinePtxOp<'a>,
        LaneIdOp<'a>,
        LaneMaskEqOp<'a>,
        LaneMaskGeOp<'a>,
        LaneMaskGtOp<'a>,
        LaneMaskLeOp<'a>,
        LaneMaskLtOp<'a>,
        LdMatrixOp<'a>,
        Log2Op<'a>,
        MBarrierArriveDropExpectTxOp<'a>,
        MBarrierArriveDropNocompleteOp<'a>,
        MBarrierArriveDropOp<'a>,
        MBarrierArriveExpectTxOp<'a>,
        MBarrierArriveNocompleteOp<'a>,
        MBarrierArriveOp<'a>,
        MBarrierCompleteTxOp<'a>,
        MBarrierExpectTxOp<'a>,
        MBarrierInitOp<'a>,
        MBarrierInvalOp<'a>,
        MBarrierTestWaitOp<'a>,
        MBarrierTryWaitOp<'a>,
        MBarrierTryWaitParityOp<'a>,
        MapaOp<'a>,
        MatchSyncOp<'a>,
        MembarOp<'a>,
        MmaBlockScaleOp<'a>,
        MmaOp<'a>,
        MmaSpBlockScaleOp<'a>,
        MmaSpOp<'a>,
        MovMatrixOp<'a>,
        NanosleepOp<'a>,
        PMEventOp<'a>,
        PermuteOp<'a>,
        PrefetchOp<'a>,
        RcpApproxFtzF32Op<'a>,
        ReduxOp<'a>,
        RsqrtOp<'a>,
        SetMaxRegisterOp<'a>,
        ShflOp<'a>,
        SinOp<'a>,
        SmDimOp<'a>,
        SmIdOp<'a>,
        SqrtApproxOp<'a>,
        SqrtOp<'a>,
        StMatrixOp<'a>,
        SubFOp<'a>,
        SyncWarpOp<'a>,
        Tcgen05AllocOp<'a>,
        Tcgen05CommitOp<'a>,
        Tcgen05CpOp<'a>,
        Tcgen05DeallocOp<'a>,
        Tcgen05FenceOp<'a>,
        Tcgen05LdOp<'a>,
        Tcgen05LdRedOp<'a>,
        Tcgen05MMABlockScaleOp<'a>,
        Tcgen05MMAOp<'a>,
        Tcgen05MMASparseBlockScaleOp<'a>,
        Tcgen05MMASparseOp<'a>,
        Tcgen05MMAWsOp<'a>,
        Tcgen05MMAWsSparseOp<'a>,
        Tcgen05MmaSmemDescOp<'a>,
        Tcgen05RelinquishAllocPermitOp<'a>,
        Tcgen05ShiftOp<'a>,
        Tcgen05StOp<'a>,
        Tcgen05WaitOp<'a>,
        TensormapReplaceOp<'a>,
        ThreadIdXOp<'a>,
        ThreadIdYOp<'a>,
        ThreadIdZOp<'a>,
        TotalSmemSize<'a>,
        VoteSyncOp<'a>,
        WMMALoadOp<'a>,
        WMMAMmaOp<'a>,
        WMMAStoreOp<'a>,
        WarpDimOp<'a>,
        WarpIdOp<'a>,
        WarpSizeOp<'a>,
        WgmmaFenceAlignedOp<'a>,
        WgmmaGroupSyncAlignedOp<'a>,
        WgmmaMmaAsyncOp<'a>,
        WgmmaWaitGroupSyncOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum NvvmDialect<'a> {}

#[cfg(test)]
mod tests {
    use super::infer_text;

    #[test]
    fn a_struct_is_its_first_element() {
        assert_eq!(infer_text("!llvm.struct<(f32, f32)>", true), Some("f32"));
        assert_eq!(infer_text("vector<2xf16>", false), Some("f16"));
        assert_eq!(infer_text("i32", false), None);
        assert_eq!(infer_text("i32", true), Some("s32"));
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept nvvm_combined_0 {
            input: r#"func.func @nvvm_cos_f32(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 : f32
  return %0 : f32
}

func.func @nvvm_cos_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 {ftz = true} : f32
  return %0 : f32
}

func.func @nvvm_sin_f32(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 : f32
  return %0 : f32
}

func.func @nvvm_sin_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 {ftz = true} : f32
  return %0 : f32
}

func.func @nvvm_lg2_f32(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 : f32
  return %0 : f32
}

func.func @nvvm_lg2_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 {ftz = true} : f32
  return %0 : f32
}

func.func @nvvm_ex2_f32(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 : f32
  return %0 : f32
}

func.func @nvvm_ex2_ftz_f32(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 {ftz = true} : f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @nvvm_cos_f32(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_cos_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 {ftz = true} : f32
    return %0 : f32
  }
  func.func @nvvm_sin_f32(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_sin_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 {ftz = true} : f32
    return %0 : f32
  }
  func.func @nvvm_lg2_f32(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_lg2_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 {ftz = true} : f32
    return %0 : f32
  }
  func.func @nvvm_ex2_f32(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 : f32
    return %0 : f32
  }
  func.func @nvvm_ex2_ftz_f32(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 {ftz = true} : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_cos_f32"}> ({
  ^bb0(%arg7: f32):
    %7 = "nvvm.cos"(%arg7) <{ftz = false}> : (f32) -> f32
    "func.return"(%7) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_cos_ftz_f32"}> ({
  ^bb0(%arg6: f32):
    %6 = "nvvm.cos"(%arg6) <{ftz = true}> : (f32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_sin_f32"}> ({
  ^bb0(%arg5: f32):
    %5 = "nvvm.sin"(%arg5) <{ftz = false}> : (f32) -> f32
    "func.return"(%5) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_sin_ftz_f32"}> ({
  ^bb0(%arg4: f32):
    %4 = "nvvm.sin"(%arg4) <{ftz = true}> : (f32) -> f32
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_lg2_f32"}> ({
  ^bb0(%arg3: f32):
    %3 = "nvvm.log2"(%arg3) <{ftz = false}> : (f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_lg2_ftz_f32"}> ({
  ^bb0(%arg2: f32):
    %2 = "nvvm.log2"(%arg2) <{ftz = true}> : (f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_ex2_f32"}> ({
  ^bb0(%arg1: f32):
    %1 = "nvvm.ex2"(%arg1) <{ftz = false}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_ex2_ftz_f32"}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.ex2"(%arg0) <{ftz = true}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_combined_1 {
            input: r#"llvm.func @nvvm_sin(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_sin_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.sin %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_cos(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_cos_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.cos %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_lg2(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_lg2_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.log2 %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_ex2(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @nvvm_ex2_ftz(%arg0: f32) -> f32 {
  %0 = nvvm.ex2 %arg0 {ftz = true} : f32
  llvm.return %0 : f32
}
"#,
            custom: r#"module {
  llvm.func @nvvm_sin(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_sin_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.sin %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_cos(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_cos_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.cos %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_lg2(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_lg2_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.log2 %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_ex2(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @nvvm_ex2_ftz(%arg0: f32) -> f32 {
    %0 = nvvm.ex2 %arg0 {ftz = true} : f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_sin", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: f32):
    %7 = "nvvm.sin"(%arg7) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%7) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_sin_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32):
    %6 = "nvvm.sin"(%arg6) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%6) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_cos", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: f32):
    %5 = "nvvm.cos"(%arg5) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%5) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_cos_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f32):
    %4 = "nvvm.cos"(%arg4) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%4) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_lg2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: f32):
    %3 = "nvvm.log2"(%arg3) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%3) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_lg2_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32):
    %2 = "nvvm.log2"(%arg2) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_ex2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f32):
    %1 = "nvvm.ex2"(%arg1) <{ftz = false}> : (f32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_ex2_ftz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.ex2"(%arg0) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_combined_2 {
            input: r#"gpu.module @module{
    gpu.func @kernel_1() kernel {
        %tidx = nvvm.read.ptx.sreg.tid.x range <i32, 0, 32> : i32
        %tidy = nvvm.read.ptx.sreg.tid.y range <i32, 0, 128> : i32
        %tidz = nvvm.read.ptx.sreg.tid.z range <i32, 0, 4> : i32
        %cidx = nvvm.read.ptx.sreg.cluster.ctaid.x : i32 // unspecified range
        %cond = ub.poison : i1
        %c64 = arith.constant 64 : i32
        
        %1 = arith.cmpi sgt, %tidx, %c64 : i32
        scf.if %1 {
            gpu.printf "threadidx"
        }
        %2 = arith.cmpi sgt, %tidy, %c64 : i32
        scf.if %2 {
            gpu.printf "threadidy"
        }
        %3 = arith.cmpi sgt, %tidz, %c64 : i32
        scf.if %3 {
            gpu.printf "threadidz"
        }
        %4 = arith.select %cond, %cidx, %c64 : i32
        gpu.printf "ctaidx", %4 : i32

        gpu.return
    }
}
"#,
            custom: r#"module {
  gpu.module @module {
    gpu.func @kernel_1() kernel {
      %0 = nvvm.read.ptx.sreg.tid.x range <i32, 0, 32> : i32
      %1 = nvvm.read.ptx.sreg.tid.y range <i32, 0, 128> : i32
      %2 = nvvm.read.ptx.sreg.tid.z range <i32, 0, 4> : i32
      %3 = nvvm.read.ptx.sreg.cluster.ctaid.x : i32
      %4 = ub.poison : i1
      %c64_i32 = arith.constant 64 : i32
      %5 = arith.cmpi sgt, %0, %c64_i32 : i32
      scf.if %5 {
        gpu.printf "threadidx"
      }
      %6 = arith.cmpi sgt, %1, %c64_i32 : i32
      scf.if %6 {
        gpu.printf "threadidy"
      }
      %7 = arith.cmpi sgt, %2, %c64_i32 : i32
      scf.if %7 {
        gpu.printf "threadidz"
      }
      %8 = arith.select %4, %3, %c64_i32 : i32
      gpu.printf "ctaidx", %8 : i32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "module"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "nvvm.read.ptx.sreg.tid.x"() <{range = #llvm.constant_range<i32, 0, 32>}> : () -> i32
      %1 = "nvvm.read.ptx.sreg.tid.y"() <{range = #llvm.constant_range<i32, 0, 128>}> : () -> i32
      %2 = "nvvm.read.ptx.sreg.tid.z"() <{range = #llvm.constant_range<i32, 0, 4>}> : () -> i32
      %3 = "nvvm.read.ptx.sreg.cluster.ctaid.x"() : () -> i32
      %4 = "ub.poison"() <{value = #ub.poison}> : () -> i1
      %5 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      %6 = "arith.cmpi"(%0, %5) <{predicate = 4 : i64}> : (i32, i32) -> i1
      "scf.if"(%6) ({
        "gpu.printf"() <{format = "threadidx"}> : () -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %7 = "arith.cmpi"(%1, %5) <{predicate = 4 : i64}> : (i32, i32) -> i1
      "scf.if"(%7) ({
        "gpu.printf"() <{format = "threadidy"}> : () -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %8 = "arith.cmpi"(%2, %5) <{predicate = 4 : i64}> : (i32, i32) -> i1
      "scf.if"(%8) ({
        "gpu.printf"() <{format = "threadidz"}> : () -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %9 = "arith.select"(%4, %3, %5) : (i1, i32, i32) -> i32
      "gpu.printf"(%9) <{format = "ctaidx"}> : (i32) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_1"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_0 {
            input: r#"func.func @nvvm_special_regs() -> i32 {
  %0 = nvvm.read.ptx.sreg.tid.x : i32
  %1 = nvvm.read.ptx.sreg.tid.y : i32
  %2 = nvvm.read.ptx.sreg.tid.z : i32
  %3 = nvvm.read.ptx.sreg.ntid.x : i32
  %4 = nvvm.read.ptx.sreg.ntid.y : i32
  %5 = nvvm.read.ptx.sreg.ntid.z : i32
  %6 = nvvm.read.ptx.sreg.ctaid.x : i32
  %7 = nvvm.read.ptx.sreg.ctaid.y : i32
  %8 = nvvm.read.ptx.sreg.ctaid.z : i32
  %9 = nvvm.read.ptx.sreg.nctaid.x : i32
  %10 = nvvm.read.ptx.sreg.nctaid.y : i32
  %11 = nvvm.read.ptx.sreg.nctaid.z : i32
  llvm.return %0 : i32
}

func.func @nvvm_rcp(%arg0: f32) -> f32 {
  %0 = nvvm.rcp.approx.ftz.f %arg0 : f32
  llvm.return %0 : f32
}

llvm.func @llvm_nvvm_barrier(%barId : i32, %numberOfThreads : i32) {
  nvvm.barrier
  nvvm.barrier id = %barId
  nvvm.barrier id = %barId number_of_threads = %numberOfThreads
  nvvm.barrier number_of_threads = %numberOfThreads
  nvvm.barrier {aligned = false}
  nvvm.barrier id = %barId number_of_threads = %numberOfThreads {aligned = false}
  llvm.return
}

llvm.func @llvm_nvvm_barrier_reduction(%barId : i32, %pred : i32) {
  %0 = nvvm.barrier.reduction #nvvm.reduction<and> %pred -> i32
  %1 = nvvm.barrier.reduction #nvvm.reduction<or> %pred -> i32
  %2 = nvvm.barrier.reduction #nvvm.reduction<popc> %pred -> i32
  %3 = nvvm.barrier.reduction #nvvm.reduction<and> %pred id = %barId -> i32
  %4 = nvvm.barrier.reduction #nvvm.reduction<and> %pred -> i32 {aligned = false}
  llvm.return
}

llvm.func @llvm_nvvm_barrier_arrive(%barId : i32, %numberOfThreads : i32) {
  nvvm.barrier.arrive number_of_threads = %numberOfThreads
  nvvm.barrier.arrive id = %barId number_of_threads = %numberOfThreads
  llvm.return
}

func.func @llvm_nvvm_cluster_arrive() {
  nvvm.cluster.arrive
  nvvm.cluster.arrive {aligned}
  llvm.return
}

func.func @llvm_nvvm_cluster_arrive_relaxed() {
  nvvm.cluster.arrive.relaxed
  nvvm.cluster.arrive.relaxed {aligned}
  llvm.return
}

func.func @llvm_nvvm_cluster_wait() {
  nvvm.cluster.wait
  nvvm.cluster.wait {aligned}
  llvm.return
}

func.func @nvvm_shfl(
    %arg0 : i32, %arg1 : i32, %arg2 : i32,
    %arg3 : i32, %arg4 : f32) -> i32 {
  %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 : i32 -> i32
  %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  %2 = nvvm.shfl.sync up %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  %3 = nvvm.shfl.sync down %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  %4 = nvvm.shfl.sync idx %arg0, %arg4, %arg1, %arg2 : f32 -> f32
  llvm.return %0 : i32
}

func.func @nvvm_shfl_pred(
    %arg0 : i32, %arg1 : i32, %arg2 : i32,
    %arg3 : i32, %arg4 : f32) -> !llvm.struct<(i32, i1)> {
  %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 {return_value_and_is_valid} : i32 -> !llvm.struct<(i32, i1)>
  %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 {return_value_and_is_valid} : f32 -> !llvm.struct<(f32, i1)>
  llvm.return %0 : !llvm.struct<(i32, i1)>
}

func.func @nvvm_vote(%arg0 : i32, %arg1 : i1) -> i32 {
  %0 = nvvm.vote.sync ballot %arg0, %arg1 -> i32
  %1 = nvvm.vote.sync all %arg0, %arg1 -> i1
  %2 = nvvm.vote.sync any %arg0, %arg1 -> i1
  %3 = nvvm.vote.sync uni %arg0, %arg1 -> i1
  llvm.return %0 : i32
}

func.func @nvvm_movmatrix(%src : i32) -> i32 {
  %dst = nvvm.movmatrix %src {shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>,
                              eltType = #nvvm.ld_st_matrix_elt_type<b16>} : i32
  llvm.return %dst : i32
}

func.func @llvm_nvvm_bar_warp_sync(%mask : i32) {
  nvvm.bar.warp.sync %mask : i32
  llvm.return
}

func.func @nvvm_mma_m8n8k4_row_col_f32_f32(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
               %b0 : vector<2xf16>, %b1 : vector<2xf16>,
               %c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32, %c4 : f32, %c5 : f32, %c6 : f32, %c7 : f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3, %c4, %c5, %c6, %c7]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
  llvm.return %0 : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
}

func.func @nvvm_mma_m8n8k4_f16_f16(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
                              %b0 : vector<2xf16>, %b1 : vector<2xf16>,
                              %c0 : vector<2xf16>, %c1 : vector<2xf16>, %c2 : vector<2xf16>, %c3 : vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (vector<2xf16>,vector<2xf16>,vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
  llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
}

func.func @nvvm_mma_m16n8k8_bf16_bf16(%a0 : i32, %a1 : i32, %b0 : i32,
                              %c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<bf16>, multiplicandBPtxType = #nvvm.mma_type<bf16>,
     shape = #nvvm.shape<m = 16, n = 8, k = 8>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
}

func.func @nvvm_mma_m16n8k16_bf16_bf16(%a0 : i32, %a1 : i32, %a2 : i32, %a3 : i32,
                              %b0 : i32, %b1 : i32,
                              %c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<bf16>, multiplicandBPtxType = #nvvm.mma_type<bf16>,
     shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
}

func.func @nvvm_mma_m16n8k16_e4m3_e4m3(%a0 : i32, %a1 : i32,
                              %b0 : i32,
                              %c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>,
     shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
}

func.func @nvvm_mma_m16n8k32_e4m3_e5m2(%a0 : i32, %a1 : i32, %a2 : i32, %a3 : i32,
                              %b0 : i32, %b1 : i32,
                              %c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e5m2>,
     shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
}

func.func @nvvm_mma_m16n8k16_e4m3_e4m3_f16(%a0 : i32, %a1 : i32,
                              %b0 : i32,
                              %c0 : vector<2xf16>, %c1 : vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>,
     shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

func.func @nvvm_mma_m16n8k32_e4m3_e5m2_f16(%a0 : i32, %a1 : i32, %a2 : i32, %a3 : i32,
                              %b0 : i32, %b1 : i32,
                              %c0 : vector<2xf16>, %c1 : vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e5m2>,
     shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

func.func @nvvm_mma_m8n8k16_s8_s8(%a0 : i32, %b0 : i32,
                             %c0 : i32, %c1 : i32) -> !llvm.struct<(i32, i32)> {
  %0 = nvvm.mma.sync A[%a0] B[%b0] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>,
     intOverflowBehavior=#nvvm.mma_int_overflow<wrapped>,
     shape = #nvvm.shape<m = 8, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32, i32)>
  llvm.return %0 : !llvm.struct<(i32, i32)>
}

func.func @nvvm_mma_m16n8k8_f16_f16(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
                               %b0 : vector<2xf16>,
                               %c0 : vector<2xf16>, %c1 : vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     shape = #nvvm.shape<m = 16, n = 8, k = 8>} : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

func.func @nvvm_mma_m16n8k16_f16_f16(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
                                %a2 : vector<2xf16>, %a3 : vector<2xf16>,
                                %b0 : vector<2xf16>, %b1 : vector<2xf16>,
                                %c0 : vector<2xf16>, %c1 : vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

func.func @nvvm_mma_m16n8k16_f32_f32(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
                                %a2 : vector<2xf16>, %a3 : vector<2xf16>,
                                %b0 : vector<2xf16>, %b1 : vector<2xf16>,
                                %c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
}

func.func @nvvm_mma_m16n8k4_tf32_f32(%a0 : i32, %a1 : i32,
                                     %b0 : i32,
                                     %c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<tf32>, multiplicandBPtxType = #nvvm.mma_type<tf32>,
     shape = #nvvm.shape<m = 16, n = 8, k = 4>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
}

func.func @nvvm_mma_m16n8k16_s8_s8(%a0 : i32, %a1 : i32, %b0 : i32,
                              %c0 : i32, %c1 : i32, %c2 : i32, %c3 : i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>,
     intOverflowBehavior=#nvvm.mma_int_overflow<wrapped>,
     shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32,i32,i32,i32)>
  llvm.return %0 : !llvm.struct<(i32,i32,i32,i32)>
}

func.func @nvvm_mma_m16n8k16_s8_u8(%a0 : i32, %a1 : i32,
                                %b0 : i32,
                                %c0 : i32, %c1 : i32, %c2 : i32, %c3 : i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<u8>,
     intOverflowBehavior=#nvvm.mma_int_overflow<satfinite>,
     shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32,i32,i32,i32)>
  llvm.return %0 : !llvm.struct<(i32,i32,i32,i32)>
}

func.func @nvvm_mma_m16n8k256_b1_b1(%a0 : i32, %a1 : i32, %a2 : i32, %a3 : i32,
                               %b0 : i32, %b1 : i32,
                               %c0 : i32, %c1 : i32, %c2 : i32, %c3 : i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>,
     b1Op = #nvvm.mma_b1op<xor_popc>, shape = #nvvm.shape<m = 16, n = 8, k = 256>} : (i32, i32, i32) -> !llvm.struct<(i32,i32,i32,i32)>
  llvm.return %0 : !llvm.struct<(i32,i32,i32,i32)>
}

func.func @nvvm_mma_m16n8k128_b1_b1(%a0 : i32, %a1 : i32,
                               %b0 : i32,
                               %c0 : i32, %c1 : i32, %c2 : i32, %c3 : i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>,
     b1Op = #nvvm.mma_b1op<xor_popc>,
     shape = #nvvm.shape<m = 16, n = 8, k = 128>} : (i32, i32, i32) -> !llvm.struct<(i32,i32,i32,i32)>
  llvm.return %0 : !llvm.struct<(i32,i32,i32,i32)>
}

func.func @nvvm_mma_m8n8k128_b1_b1(%a0 : i32,
                              %b0 : i32,
                              %c0 : i32, %c1 : i32) -> !llvm.struct<(i32, i32)> {
  %0 = nvvm.mma.sync A[%a0] B[%b0] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>,
     b1Op = #nvvm.mma_b1op<xor_popc>, shape = #nvvm.shape<m = 8, n = 8, k = 128>} : (i32, i32, i32) -> !llvm.struct<(i32,i32)>
  llvm.return %0 : !llvm.struct<(i32,i32)>
}

func.func @nvvm_mma_m16n8k32_s4_s4(%a0 : i32, %a1 : i32,
                               %b0 : i32,
                               %c0 : i32, %c1 : i32, %c2 : i32, %c3 : i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<s4>, multiplicandBPtxType = #nvvm.mma_type<s4>,
     intOverflowBehavior=#nvvm.mma_int_overflow<wrapped>,
     shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, i32) -> !llvm.struct<(i32,i32,i32,i32)>
  llvm.return %0 : !llvm.struct<(i32,i32,i32,i32)>
}

func.func @nvvm_wmma_load_tf32(%arg0: !llvm.ptr, %arg1 : i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %0 = nvvm.wmma.load %arg0, %arg1
    {eltype = #nvvm.mma_type<tf32>, frag = #nvvm.mma_frag<a>, k = 8 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
    : (!llvm.ptr) -> !llvm.struct<(i32, i32, i32, i32)>
  llvm.return %0 : !llvm.struct<(i32, i32, i32, i32)>
}

func.func @nvvm_wmma_mma(%0 : i32, %1 : i32, %2 : i32, %3 : i32, %4 : i32, %5 : i32,
                    %6 : i32, %7 : i32, %8 : f32, %9 : f32, %10 : f32,
                    %11 : f32, %12 : f32, %13 : f32, %14 : f32, %15 : f32)
                   -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)> {
  %r = nvvm.wmma.mma %0, %1, %2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12, %13, %14, %15
    {eltypeA = #nvvm.mma_type<tf32>, eltypeB = #nvvm.mma_type<f32>, k = 8 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
    : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, f32, f32, f32, f32)
    -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
  llvm.return %r : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
}

llvm.func @cp_async(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>) {
  nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = ca : !llvm.ptr<3>, !llvm.ptr<1>
  nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = cg : !llvm.ptr<3>, !llvm.ptr<1>
  nvvm.cp.async.commit.group
  nvvm.cp.async.wait.group 0
  llvm.return
}

llvm.func @redux_sync(%value : i32, %offset : i32) -> i32 {
  %r1 = nvvm.redux.sync add %value, %offset : i32 -> i32
  %r2 = nvvm.redux.sync max %value, %offset : i32 -> i32
  %r3 = nvvm.redux.sync min %value, %offset : i32 -> i32
  %r5 = nvvm.redux.sync umax %value, %offset : i32 -> i32
  %r6 = nvvm.redux.sync umin %value, %offset : i32 -> i32
  %r7 = nvvm.redux.sync and %value, %offset : i32 -> i32
  %r8 = nvvm.redux.sync or %value, %offset : i32 -> i32
  %r9 = nvvm.redux.sync xor %value, %offset : i32 -> i32
  llvm.return %r1 : i32
}

llvm.func @redux_sync_f32(%value: f32, %offset: i32) -> f32 {
  %r1 = nvvm.redux.sync fmin %value, %offset: f32 -> f32
  %r2 = nvvm.redux.sync fmin %value, %offset {abs = true}: f32 -> f32
  %r3 = nvvm.redux.sync fmin %value, %offset {NaN = true}: f32 -> f32
  %r4 = nvvm.redux.sync fmin %value, %offset {abs = true, NaN = true}: f32 -> f32
  %r5 = nvvm.redux.sync fmax %value, %offset: f32 -> f32
  %r6 = nvvm.redux.sync fmax %value, %offset {abs = true}: f32 -> f32
  %r7 = nvvm.redux.sync fmax %value, %offset {NaN = true}: f32 -> f32
  %r8 = nvvm.redux.sync fmax %value, %offset {abs = true, NaN = true}: f32 -> f32
  llvm.return %r1 : f32
}
"#,
            custom: r#"module {
  func.func @nvvm_special_regs() -> i32 {
    %0 = nvvm.read.ptx.sreg.tid.x : i32
    %1 = nvvm.read.ptx.sreg.tid.y : i32
    %2 = nvvm.read.ptx.sreg.tid.z : i32
    %3 = nvvm.read.ptx.sreg.ntid.x : i32
    %4 = nvvm.read.ptx.sreg.ntid.y : i32
    %5 = nvvm.read.ptx.sreg.ntid.z : i32
    %6 = nvvm.read.ptx.sreg.ctaid.x : i32
    %7 = nvvm.read.ptx.sreg.ctaid.y : i32
    %8 = nvvm.read.ptx.sreg.ctaid.z : i32
    %9 = nvvm.read.ptx.sreg.nctaid.x : i32
    %10 = nvvm.read.ptx.sreg.nctaid.y : i32
    %11 = nvvm.read.ptx.sreg.nctaid.z : i32
    llvm.return %0 : i32
  }
  func.func @nvvm_rcp(%arg0: f32) -> f32 {
    %0 = nvvm.rcp.approx.ftz.f %arg0 : f32
    llvm.return %0 : f32
  }
  llvm.func @llvm_nvvm_barrier(%arg0: i32, %arg1: i32) {
    nvvm.barrier
    nvvm.barrier id = %arg0
    nvvm.barrier id = %arg0 number_of_threads = %arg1
    nvvm.barrier number_of_threads = %arg1
    nvvm.barrier {aligned = false}
    nvvm.barrier id = %arg0 number_of_threads = %arg1 {aligned = false}
    llvm.return
  }
  llvm.func @llvm_nvvm_barrier_reduction(%arg0: i32, %arg1: i32) {
    %0 = nvvm.barrier.reduction #nvvm.reduction<and> %arg1 -> i32
    %1 = nvvm.barrier.reduction #nvvm.reduction<or> %arg1 -> i32
    %2 = nvvm.barrier.reduction #nvvm.reduction<popc> %arg1 -> i32
    %3 = nvvm.barrier.reduction #nvvm.reduction<and> %arg1 id = %arg0 -> i32
    %4 = nvvm.barrier.reduction #nvvm.reduction<and> %arg1 -> i32 {aligned = false}
    llvm.return
  }
  llvm.func @llvm_nvvm_barrier_arrive(%arg0: i32, %arg1: i32) {
    nvvm.barrier.arrive number_of_threads = %arg1
    nvvm.barrier.arrive id = %arg0 number_of_threads = %arg1
    llvm.return
  }
  func.func @llvm_nvvm_cluster_arrive() {
    nvvm.cluster.arrive
    nvvm.cluster.arrive {aligned}
    llvm.return
  }
  func.func @llvm_nvvm_cluster_arrive_relaxed() {
    nvvm.cluster.arrive.relaxed
    nvvm.cluster.arrive.relaxed {aligned}
    llvm.return
  }
  func.func @llvm_nvvm_cluster_wait() {
    nvvm.cluster.wait
    nvvm.cluster.wait {aligned}
    llvm.return
  }
  func.func @nvvm_shfl(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32) -> i32 {
    %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 : i32 -> i32
    %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    %2 = nvvm.shfl.sync up %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    %3 = nvvm.shfl.sync down %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    %4 = nvvm.shfl.sync idx %arg0, %arg4, %arg1, %arg2 : f32 -> f32
    llvm.return %0 : i32
  }
  func.func @nvvm_shfl_pred(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: f32) -> !llvm.struct<(i32, i1)> {
    %0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 {return_value_and_is_valid} : i32 -> !llvm.struct<(i32, i1)>
    %1 = nvvm.shfl.sync bfly %arg0, %arg4, %arg1, %arg2 {return_value_and_is_valid} : f32 -> !llvm.struct<(f32, i1)>
    llvm.return %0 : !llvm.struct<(i32, i1)>
  }
  func.func @nvvm_vote(%arg0: i32, %arg1: i1) -> i32 {
    %0 = nvvm.vote.sync ballot %arg0, %arg1 -> i32
    %1 = nvvm.vote.sync all %arg0, %arg1 -> i1
    %2 = nvvm.vote.sync any %arg0, %arg1 -> i1
    %3 = nvvm.vote.sync uni %arg0, %arg1 -> i1
    llvm.return %0 : i32
  }
  func.func @nvvm_movmatrix(%arg0: i32) -> i32 {
    %0 = nvvm.movmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : i32
    llvm.return %0 : i32
  }
  func.func @llvm_nvvm_bar_warp_sync(%arg0: i32) {
    nvvm.bar.warp.sync %arg0 : i32
    llvm.return
  }
  func.func @nvvm_mma_m8n8k4_row_col_f32_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2, %arg3]  C[%arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
  }
  func.func @nvvm_mma_m8n8k4_f16_f16(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf16>, %arg5: vector<2xf16>, %arg6: vector<2xf16>, %arg7: vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2, %arg3]  C[%arg4, %arg5, %arg6, %arg7]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
    llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
  }
  func.func @nvvm_mma_m16n8k8_bf16_bf16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32, %arg5: f32, %arg6: f32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4, %arg5, %arg6]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<bf16>, multiplicandBPtxType = #nvvm.mma_type<bf16>, shape = #nvvm.shape<m = 16, n = 8, k = 8>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
  }
  func.func @nvvm_mma_m16n8k16_bf16_bf16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: f32, %arg7: f32, %arg8: f32, %arg9: f32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1, %arg2, %arg3]  B[%arg4, %arg5]  C[%arg6, %arg7, %arg8, %arg9]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<bf16>, multiplicandBPtxType = #nvvm.mma_type<bf16>, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
  }
  func.func @nvvm_mma_m16n8k16_e4m3_e4m3(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32, %arg5: f32, %arg6: f32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4, %arg5, %arg6]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
  }
  func.func @nvvm_mma_m16n8k32_e4m3_e5m2(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: f32, %arg7: f32, %arg8: f32, %arg9: f32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1, %arg2, %arg3]  B[%arg4, %arg5]  C[%arg6, %arg7, %arg8, %arg9]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
  }
  func.func @nvvm_mma_m16n8k16_e4m3_e4m3_f16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: vector<2xf16>, %arg4: vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  func.func @nvvm_mma_m16n8k32_e4m3_e5m2_f16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: vector<2xf16>, %arg7: vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1, %arg2, %arg3]  B[%arg4, %arg5]  C[%arg6, %arg7]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  func.func @nvvm_mma_m8n8k16_s8_s8(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) -> !llvm.struct<(i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0]  B[%arg1]  C[%arg2, %arg3]  {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, shape = #nvvm.shape<m = 8, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32)>
  }
  func.func @nvvm_mma_m16n8k8_f16_f16(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, shape = #nvvm.shape<m = 16, n = 8, k = 8>} : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  func.func @nvvm_mma_m16n8k16_f16_f16(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf16>, %arg5: vector<2xf16>, %arg6: vector<2xf16>, %arg7: vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1, %arg2, %arg3]  B[%arg4, %arg5]  C[%arg6, %arg7]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  func.func @nvvm_mma_m16n8k16_f32_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf16>, %arg5: vector<2xf16>, %arg6: f32, %arg7: f32, %arg8: f32, %arg9: f32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1, %arg2, %arg3]  B[%arg4, %arg5]  C[%arg6, %arg7, %arg8, %arg9]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
  }
  func.func @nvvm_mma_m16n8k4_tf32_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32, %arg5: f32, %arg6: f32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4, %arg5, %arg6]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<tf32>, multiplicandBPtxType = #nvvm.mma_type<tf32>, shape = #nvvm.shape<m = 16, n = 8, k = 4>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
  }
  func.func @nvvm_mma_m16n8k16_s8_s8(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4, %arg5, %arg6]  {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32, i32, i32)>
  }
  func.func @nvvm_mma_m16n8k16_s8_u8(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4, %arg5, %arg6]  {intOverflowBehavior = #nvvm.mma_int_overflow<satfinite>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<u8>, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32, i32, i32)>
  }
  func.func @nvvm_mma_m16n8k256_b1_b1(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1, %arg2, %arg3]  B[%arg4, %arg5]  C[%arg6, %arg7, %arg8, %arg9]  {b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, shape = #nvvm.shape<m = 16, n = 8, k = 256>} : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32, i32, i32)>
  }
  func.func @nvvm_mma_m16n8k128_b1_b1(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4, %arg5, %arg6]  {b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, shape = #nvvm.shape<m = 16, n = 8, k = 128>} : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32, i32, i32)>
  }
  func.func @nvvm_mma_m8n8k128_b1_b1(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) -> !llvm.struct<(i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0]  B[%arg1]  C[%arg2, %arg3]  {b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, shape = #nvvm.shape<m = 8, n = 8, k = 128>} : (i32, i32, i32) -> !llvm.struct<(i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32)>
  }
  func.func @nvvm_mma_m16n8k32_s4_s4(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0, %arg1]  B[%arg2]  C[%arg3, %arg4, %arg5, %arg6]  {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s4>, multiplicandBPtxType = #nvvm.mma_type<s4>, shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32, i32, i32)>
  }
  func.func @nvvm_wmma_load_tf32(%arg0: !llvm.ptr, %arg1: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = nvvm.wmma.load %arg0, %arg1 {eltype = #nvvm.mma_type<tf32>, frag = #nvvm.mma_frag<a>, k = 8 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32} : (!llvm.ptr) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32, i32, i32)>
  }
  func.func @nvvm_wmma_mma(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: f32, %arg13: f32, %arg14: f32, %arg15: f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)> {
    %0 = nvvm.wmma.mma %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15 {eltypeA = #nvvm.mma_type<tf32>, eltypeB = #nvvm.mma_type<f32>, k = 8 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32} : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
  }
  llvm.func @cp_async(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>) {
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = ca : !llvm.ptr<3>, !llvm.ptr<1>
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = cg : !llvm.ptr<3>, !llvm.ptr<1>
    nvvm.cp.async.commit.group
    nvvm.cp.async.wait.group 0
    llvm.return
  }
  llvm.func @redux_sync(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.redux.sync add %arg0, %arg1 : i32 -> i32
    %1 = nvvm.redux.sync max %arg0, %arg1 : i32 -> i32
    %2 = nvvm.redux.sync min %arg0, %arg1 : i32 -> i32
    %3 = nvvm.redux.sync umax %arg0, %arg1 : i32 -> i32
    %4 = nvvm.redux.sync umin %arg0, %arg1 : i32 -> i32
    %5 = nvvm.redux.sync and %arg0, %arg1 : i32 -> i32
    %6 = nvvm.redux.sync or %arg0, %arg1 : i32 -> i32
    %7 = nvvm.redux.sync xor %arg0, %arg1 : i32 -> i32
    llvm.return %0 : i32
  }
  llvm.func @redux_sync_f32(%arg0: f32, %arg1: i32) -> f32 {
    %0 = nvvm.redux.sync fmin %arg0, %arg1 : f32 -> f32
    %1 = nvvm.redux.sync fmin %arg0, %arg1 {abs = true} : f32 -> f32
    %2 = nvvm.redux.sync fmin %arg0, %arg1 {NaN = true} : f32 -> f32
    %3 = nvvm.redux.sync fmin %arg0, %arg1 {NaN = true, abs = true} : f32 -> f32
    %4 = nvvm.redux.sync fmax %arg0, %arg1 : f32 -> f32
    %5 = nvvm.redux.sync fmax %arg0, %arg1 {abs = true} : f32 -> f32
    %6 = nvvm.redux.sync fmax %arg0, %arg1 {NaN = true} : f32 -> f32
    %7 = nvvm.redux.sync fmax %arg0, %arg1 {NaN = true, abs = true} : f32 -> f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "nvvm_special_regs"}> ({
    %55 = "nvvm.read.ptx.sreg.tid.x"() : () -> i32
    %56 = "nvvm.read.ptx.sreg.tid.y"() : () -> i32
    %57 = "nvvm.read.ptx.sreg.tid.z"() : () -> i32
    %58 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    %59 = "nvvm.read.ptx.sreg.ntid.y"() : () -> i32
    %60 = "nvvm.read.ptx.sreg.ntid.z"() : () -> i32
    %61 = "nvvm.read.ptx.sreg.ctaid.x"() : () -> i32
    %62 = "nvvm.read.ptx.sreg.ctaid.y"() : () -> i32
    %63 = "nvvm.read.ptx.sreg.ctaid.z"() : () -> i32
    %64 = "nvvm.read.ptx.sreg.nctaid.x"() : () -> i32
    %65 = "nvvm.read.ptx.sreg.nctaid.y"() : () -> i32
    %66 = "nvvm.read.ptx.sreg.nctaid.z"() : () -> i32
    "llvm.return"(%55) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "nvvm_rcp"}> ({
  ^bb0(%arg187: f32):
    %54 = "nvvm.rcp.approx.ftz.f"(%arg187) : (f32) -> f32
    "llvm.return"(%54) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_barrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg185: i32, %arg186: i32):
    "nvvm.barrier"() <{aligned = true, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "nvvm.barrier"(%arg185) <{aligned = true, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
    "nvvm.barrier"(%arg185, %arg186) <{aligned = true, operandSegmentSizes = array<i32: 1, 1>}> : (i32, i32) -> ()
    "nvvm.barrier"(%arg186) <{aligned = true, operandSegmentSizes = array<i32: 0, 1>}> : (i32) -> ()
    "nvvm.barrier"() <{aligned = false, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "nvvm.barrier"(%arg185, %arg186) <{aligned = false, operandSegmentSizes = array<i32: 1, 1>}> : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_barrier_reduction", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg183: i32, %arg184: i32):
    %49 = "nvvm.barrier.reduction"(%arg184) <{aligned = true, reductionOp = #nvvm.reduction<and>}> : (i32) -> i32
    %50 = "nvvm.barrier.reduction"(%arg184) <{aligned = true, reductionOp = #nvvm.reduction<or>}> : (i32) -> i32
    %51 = "nvvm.barrier.reduction"(%arg184) <{aligned = true, reductionOp = #nvvm.reduction<popc>}> : (i32) -> i32
    %52 = "nvvm.barrier.reduction"(%arg183, %arg184) <{aligned = true, reductionOp = #nvvm.reduction<and>}> : (i32, i32) -> i32
    %53 = "nvvm.barrier.reduction"(%arg184) <{aligned = false, reductionOp = #nvvm.reduction<and>}> : (i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_barrier_arrive", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg181: i32, %arg182: i32):
    "nvvm.barrier.arrive"(%arg182) <{aligned = true}> : (i32) -> ()
    "nvvm.barrier.arrive"(%arg181, %arg182) <{aligned = true}> : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "llvm_nvvm_cluster_arrive"}> ({
    "nvvm.cluster.arrive"() : () -> ()
    "nvvm.cluster.arrive"() <{aligned}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "llvm_nvvm_cluster_arrive_relaxed"}> ({
    "nvvm.cluster.arrive.relaxed"() : () -> ()
    "nvvm.cluster.arrive.relaxed"() <{aligned}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "llvm_nvvm_cluster_wait"}> ({
    "nvvm.cluster.wait"() : () -> ()
    "nvvm.cluster.wait"() <{aligned}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, f32) -> i32, sym_name = "nvvm_shfl"}> ({
  ^bb0(%arg176: i32, %arg177: i32, %arg178: i32, %arg179: i32, %arg180: f32):
    %44 = "nvvm.shfl.sync"(%arg176, %arg179, %arg177, %arg178) <{kind = #nvvm<shfl_kind bfly>}> : (i32, i32, i32, i32) -> i32
    %45 = "nvvm.shfl.sync"(%arg176, %arg180, %arg177, %arg178) <{kind = #nvvm<shfl_kind bfly>}> : (i32, f32, i32, i32) -> f32
    %46 = "nvvm.shfl.sync"(%arg176, %arg180, %arg177, %arg178) <{kind = #nvvm<shfl_kind up>}> : (i32, f32, i32, i32) -> f32
    %47 = "nvvm.shfl.sync"(%arg176, %arg180, %arg177, %arg178) <{kind = #nvvm<shfl_kind down>}> : (i32, f32, i32, i32) -> f32
    %48 = "nvvm.shfl.sync"(%arg176, %arg180, %arg177, %arg178) <{kind = #nvvm<shfl_kind idx>}> : (i32, f32, i32, i32) -> f32
    "llvm.return"(%44) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, f32) -> !llvm.struct<(i32, i1)>, sym_name = "nvvm_shfl_pred"}> ({
  ^bb0(%arg171: i32, %arg172: i32, %arg173: i32, %arg174: i32, %arg175: f32):
    %42 = "nvvm.shfl.sync"(%arg171, %arg174, %arg172, %arg173) <{kind = #nvvm<shfl_kind bfly>, return_value_and_is_valid}> : (i32, i32, i32, i32) -> !llvm.struct<(i32, i1)>
    %43 = "nvvm.shfl.sync"(%arg171, %arg175, %arg172, %arg173) <{kind = #nvvm<shfl_kind bfly>, return_value_and_is_valid}> : (i32, f32, i32, i32) -> !llvm.struct<(f32, i1)>
    "llvm.return"(%42) : (!llvm.struct<(i32, i1)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i1) -> i32, sym_name = "nvvm_vote"}> ({
  ^bb0(%arg169: i32, %arg170: i1):
    %38 = "nvvm.vote.sync"(%arg169, %arg170) <{kind = #nvvm<vote_sync_kind ballot>}> : (i32, i1) -> i32
    %39 = "nvvm.vote.sync"(%arg169, %arg170) <{kind = #nvvm<vote_sync_kind all>}> : (i32, i1) -> i1
    %40 = "nvvm.vote.sync"(%arg169, %arg170) <{kind = #nvvm<vote_sync_kind any>}> : (i32, i1) -> i1
    %41 = "nvvm.vote.sync"(%arg169, %arg170) <{kind = #nvvm<vote_sync_kind uni>}> : (i32, i1) -> i1
    "llvm.return"(%38) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i32, sym_name = "nvvm_movmatrix"}> ({
  ^bb0(%arg168: i32):
    %37 = "nvvm.movmatrix"(%arg168) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (i32) -> i32
    "llvm.return"(%37) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "llvm_nvvm_bar_warp_sync"}> ({
  ^bb0(%arg167: i32):
    "nvvm.bar.warp.sync"(%arg167) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>, sym_name = "nvvm_mma_m8n8k4_row_col_f32_f32"}> ({
  ^bb0(%arg155: vector<2xf16>, %arg156: vector<2xf16>, %arg157: vector<2xf16>, %arg158: vector<2xf16>, %arg159: f32, %arg160: f32, %arg161: f32, %arg162: f32, %arg163: f32, %arg164: f32, %arg165: f32, %arg166: f32):
    %36 = "nvvm.mma.sync"(%arg155, %arg156, %arg157, %arg158, %arg159, %arg160, %arg161, %arg162, %arg163, %arg164, %arg165, %arg166) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 8>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
    "llvm.return"(%36) : (!llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>, sym_name = "nvvm_mma_m8n8k4_f16_f16"}> ({
  ^bb0(%arg147: vector<2xf16>, %arg148: vector<2xf16>, %arg149: vector<2xf16>, %arg150: vector<2xf16>, %arg151: vector<2xf16>, %arg152: vector<2xf16>, %arg153: vector<2xf16>, %arg154: vector<2xf16>):
    %35 = "nvvm.mma.sync"(%arg147, %arg148, %arg149, %arg150, %arg151, %arg152, %arg153, %arg154) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%35) : (!llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>, sym_name = "nvvm_mma_m16n8k8_bf16_bf16"}> ({
  ^bb0(%arg140: i32, %arg141: i32, %arg142: i32, %arg143: f32, %arg144: f32, %arg145: f32, %arg146: f32):
    %34 = "nvvm.mma.sync"(%arg140, %arg141, %arg142, %arg143, %arg144, %arg145, %arg146) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<bf16>, multiplicandBPtxType = #nvvm.mma_type<bf16>, operandSegmentSizes = array<i32: 2, 1, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 8>}> : (i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%34) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>, sym_name = "nvvm_mma_m16n8k16_bf16_bf16"}> ({
  ^bb0(%arg130: i32, %arg131: i32, %arg132: i32, %arg133: i32, %arg134: i32, %arg135: i32, %arg136: f32, %arg137: f32, %arg138: f32, %arg139: f32):
    %33 = "nvvm.mma.sync"(%arg130, %arg131, %arg132, %arg133, %arg134, %arg135, %arg136, %arg137, %arg138, %arg139) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<bf16>, multiplicandBPtxType = #nvvm.mma_type<bf16>, operandSegmentSizes = array<i32: 4, 2, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (i32, i32, i32, i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%33) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>, sym_name = "nvvm_mma_m16n8k16_e4m3_e4m3"}> ({
  ^bb0(%arg123: i32, %arg124: i32, %arg125: i32, %arg126: f32, %arg127: f32, %arg128: f32, %arg129: f32):
    %32 = "nvvm.mma.sync"(%arg123, %arg124, %arg125, %arg126, %arg127, %arg128, %arg129) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, operandSegmentSizes = array<i32: 2, 1, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%32) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>, sym_name = "nvvm_mma_m16n8k32_e4m3_e5m2"}> ({
  ^bb0(%arg113: i32, %arg114: i32, %arg115: i32, %arg116: i32, %arg117: i32, %arg118: i32, %arg119: f32, %arg120: f32, %arg121: f32, %arg122: f32):
    %31 = "nvvm.mma.sync"(%arg113, %arg114, %arg115, %arg116, %arg117, %arg118, %arg119, %arg120, %arg121, %arg122) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, operandSegmentSizes = array<i32: 4, 2, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 32>}> : (i32, i32, i32, i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%31) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>, sym_name = "nvvm_mma_m16n8k16_e4m3_e4m3_f16"}> ({
  ^bb0(%arg108: i32, %arg109: i32, %arg110: i32, %arg111: vector<2xf16>, %arg112: vector<2xf16>):
    %30 = "nvvm.mma.sync"(%arg108, %arg109, %arg110, %arg111, %arg112) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, operandSegmentSizes = array<i32: 2, 1, 2>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (i32, i32, i32, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%30) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>, sym_name = "nvvm_mma_m16n8k32_e4m3_e5m2_f16"}> ({
  ^bb0(%arg100: i32, %arg101: i32, %arg102: i32, %arg103: i32, %arg104: i32, %arg105: i32, %arg106: vector<2xf16>, %arg107: vector<2xf16>):
    %29 = "nvvm.mma.sync"(%arg100, %arg101, %arg102, %arg103, %arg104, %arg105, %arg106, %arg107) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, operandSegmentSizes = array<i32: 4, 2, 2>, shape = #nvvm.shape<m = 16, n = 8, k = 32>}> : (i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%29) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>, sym_name = "nvvm_mma_m8n8k16_s8_s8"}> ({
  ^bb0(%arg96: i32, %arg97: i32, %arg98: i32, %arg99: i32):
    %28 = "nvvm.mma.sync"(%arg96, %arg97, %arg98, %arg99) <{intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 16>}> : (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%28) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>, sym_name = "nvvm_mma_m16n8k8_f16_f16"}> ({
  ^bb0(%arg91: vector<2xf16>, %arg92: vector<2xf16>, %arg93: vector<2xf16>, %arg94: vector<2xf16>, %arg95: vector<2xf16>):
    %27 = "nvvm.mma.sync"(%arg91, %arg92, %arg93, %arg94, %arg95) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 1, 2>, shape = #nvvm.shape<m = 16, n = 8, k = 8>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%27) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>, sym_name = "nvvm_mma_m16n8k16_f16_f16"}> ({
  ^bb0(%arg83: vector<2xf16>, %arg84: vector<2xf16>, %arg85: vector<2xf16>, %arg86: vector<2xf16>, %arg87: vector<2xf16>, %arg88: vector<2xf16>, %arg89: vector<2xf16>, %arg90: vector<2xf16>):
    %26 = "nvvm.mma.sync"(%arg83, %arg84, %arg85, %arg86, %arg87, %arg88, %arg89, %arg90) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 4, 2, 2>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%26) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>, sym_name = "nvvm_mma_m16n8k16_f32_f32"}> ({
  ^bb0(%arg73: vector<2xf16>, %arg74: vector<2xf16>, %arg75: vector<2xf16>, %arg76: vector<2xf16>, %arg77: vector<2xf16>, %arg78: vector<2xf16>, %arg79: f32, %arg80: f32, %arg81: f32, %arg82: f32):
    %25 = "nvvm.mma.sync"(%arg73, %arg74, %arg75, %arg76, %arg77, %arg78, %arg79, %arg80, %arg81, %arg82) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 4, 2, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%25) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>, sym_name = "nvvm_mma_m16n8k4_tf32_f32"}> ({
  ^bb0(%arg66: i32, %arg67: i32, %arg68: i32, %arg69: f32, %arg70: f32, %arg71: f32, %arg72: f32):
    %24 = "nvvm.mma.sync"(%arg66, %arg67, %arg68, %arg69, %arg70, %arg71, %arg72) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<tf32>, multiplicandBPtxType = #nvvm.mma_type<tf32>, operandSegmentSizes = array<i32: 2, 1, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 4>}> : (i32, i32, i32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%24) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>, sym_name = "nvvm_mma_m16n8k16_s8_s8"}> ({
  ^bb0(%arg59: i32, %arg60: i32, %arg61: i32, %arg62: i32, %arg63: i32, %arg64: i32, %arg65: i32):
    %23 = "nvvm.mma.sync"(%arg59, %arg60, %arg61, %arg62, %arg63, %arg64, %arg65) <{intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, operandSegmentSizes = array<i32: 2, 1, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%23) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>, sym_name = "nvvm_mma_m16n8k16_s8_u8"}> ({
  ^bb0(%arg52: i32, %arg53: i32, %arg54: i32, %arg55: i32, %arg56: i32, %arg57: i32, %arg58: i32):
    %22 = "nvvm.mma.sync"(%arg52, %arg53, %arg54, %arg55, %arg56, %arg57, %arg58) <{intOverflowBehavior = #nvvm.mma_int_overflow<satfinite>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<u8>, operandSegmentSizes = array<i32: 2, 1, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%22) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>, sym_name = "nvvm_mma_m16n8k256_b1_b1"}> ({
  ^bb0(%arg42: i32, %arg43: i32, %arg44: i32, %arg45: i32, %arg46: i32, %arg47: i32, %arg48: i32, %arg49: i32, %arg50: i32, %arg51: i32):
    %21 = "nvvm.mma.sync"(%arg42, %arg43, %arg44, %arg45, %arg46, %arg47, %arg48, %arg49, %arg50, %arg51) <{b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, operandSegmentSizes = array<i32: 4, 2, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 256>}> : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%21) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>, sym_name = "nvvm_mma_m16n8k128_b1_b1"}> ({
  ^bb0(%arg35: i32, %arg36: i32, %arg37: i32, %arg38: i32, %arg39: i32, %arg40: i32, %arg41: i32):
    %20 = "nvvm.mma.sync"(%arg35, %arg36, %arg37, %arg38, %arg39, %arg40, %arg41) <{b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, operandSegmentSizes = array<i32: 2, 1, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 128>}> : (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%20) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>, sym_name = "nvvm_mma_m8n8k128_b1_b1"}> ({
  ^bb0(%arg31: i32, %arg32: i32, %arg33: i32, %arg34: i32):
    %19 = "nvvm.mma.sync"(%arg31, %arg32, %arg33, %arg34) <{b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 128>}> : (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%19) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>, sym_name = "nvvm_mma_m16n8k32_s4_s4"}> ({
  ^bb0(%arg24: i32, %arg25: i32, %arg26: i32, %arg27: i32, %arg28: i32, %arg29: i32, %arg30: i32):
    %18 = "nvvm.mma.sync"(%arg24, %arg25, %arg26, %arg27, %arg28, %arg29, %arg30) <{intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s4>, multiplicandBPtxType = #nvvm.mma_type<s4>, operandSegmentSizes = array<i32: 2, 1, 4>, shape = #nvvm.shape<m = 16, n = 8, k = 32>}> : (i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%18) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, i32) -> !llvm.struct<(i32, i32, i32, i32)>, sym_name = "nvvm_wmma_load_tf32"}> ({
  ^bb0(%arg22: !llvm.ptr, %arg23: i32):
    %17 = "nvvm.wmma.load"(%arg22, %arg23) <{eltype = #nvvm.mma_type<tf32>, frag = #nvvm.mma_frag<a>, k = 8 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}> : (!llvm.ptr, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%17) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>, sym_name = "nvvm_wmma_mma"}> ({
  ^bb0(%arg6: i32, %arg7: i32, %arg8: i32, %arg9: i32, %arg10: i32, %arg11: i32, %arg12: i32, %arg13: i32, %arg14: f32, %arg15: f32, %arg16: f32, %arg17: f32, %arg18: f32, %arg19: f32, %arg20: f32, %arg21: f32):
    %16 = "nvvm.wmma.mma"(%arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15, %arg16, %arg17, %arg18, %arg19, %arg20, %arg21) <{eltypeA = #nvvm.mma_type<tf32>, eltypeB = #nvvm.mma_type<f32>, k = 8 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
    "llvm.return"(%16) : (!llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "cp_async", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<3>, %arg5: !llvm.ptr<1>):
    "nvvm.cp.async.shared.global"(%arg4, %arg5) <{modifier = #nvvm<load_cache_modifier ca>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>) -> ()
    "nvvm.cp.async.shared.global"(%arg4, %arg5) <{modifier = #nvvm<load_cache_modifier cg>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>) -> ()
    "nvvm.cp.async.commit.group"() : () -> ()
    "nvvm.cp.async.wait.group"() <{n = 0 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "redux_sync", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %8 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind add>, nan = false}> : (i32, i32) -> i32
    %9 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind max>, nan = false}> : (i32, i32) -> i32
    %10 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind min>, nan = false}> : (i32, i32) -> i32
    %11 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind umax>, nan = false}> : (i32, i32) -> i32
    %12 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind umin>, nan = false}> : (i32, i32) -> i32
    %13 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind and>, nan = false}> : (i32, i32) -> i32
    %14 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind or>, nan = false}> : (i32, i32) -> i32
    %15 = "nvvm.redux.sync"(%arg2, %arg3) <{abs = false, kind = #nvvm<reduction_kind xor>, nan = false}> : (i32, i32) -> i32
    "llvm.return"(%8) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "redux_sync_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: i32):
    %0 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmin>, nan = false}> : (f32, i32) -> f32
    %1 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmin>, nan = false}> : (f32, i32) -> f32
    %2 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmin>, nan = false}> {NaN = true} : (f32, i32) -> f32
    %3 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmin>, nan = false}> {NaN = true} : (f32, i32) -> f32
    %4 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmax>, nan = false}> : (f32, i32) -> f32
    %5 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmax>, nan = false}> : (f32, i32) -> f32
    %6 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = false, kind = #nvvm<reduction_kind fmax>, nan = false}> {NaN = true} : (f32, i32) -> f32
    %7 = "nvvm.redux.sync"(%arg0, %arg1) <{abs = true, kind = #nvvm<reduction_kind fmax>, nan = false}> {NaN = true} : (f32, i32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_1 {
            input: r#"llvm.func private @mbarrier_init_generic(%barrier: !llvm.ptr) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  nvvm.mbarrier.init %barrier, %count : !llvm.ptr, i32
  llvm.return
}


llvm.func private @mbarrier_init_shared(%barrier: !llvm.ptr<3>) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  nvvm.mbarrier.init %barrier, %count : !llvm.ptr<3>, i32
  llvm.return
}


llvm.func private @mbarrier_inval_generic(%barrier: !llvm.ptr) {
  nvvm.mbarrier.inval %barrier : !llvm.ptr
  llvm.return
}


llvm.func private @mbarrier_inval_shared(%barrier: !llvm.ptr<3>) {
  nvvm.mbarrier.inval %barrier : !llvm.ptr<3>
  llvm.return
}

llvm.func private @mbarrier_arrive(%barrier: !llvm.ptr) {
  %0 = nvvm.mbarrier.arrive %barrier : !llvm.ptr  -> i64
  llvm.return
}

llvm.func private @mbarrier_arrive_shared(%barrier: !llvm.ptr<3>) {
  %0 = nvvm.mbarrier.arrive %barrier : !llvm.ptr<3> -> i64
  llvm.return
}

llvm.func private @mbarrier_arrive_nocomplete(%barrier: !llvm.ptr) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  %0 = nvvm.mbarrier.arrive.nocomplete %barrier, %count : !llvm.ptr, i32 -> i64
  llvm.return
}

llvm.func private @mbarrier_arrive_nocomplete_shared(%barrier: !llvm.ptr<3>) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  %0 = nvvm.mbarrier.arrive.nocomplete %barrier, %count : !llvm.ptr<3>, i32  -> i64
  llvm.return
}

llvm.func private @mbarrier_arrive_expect_tx_predicate(%barrier: !llvm.ptr<3>, %txcount: i32, %pred: i1) {
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount, predicate = %pred : !llvm.ptr<3>, i32, i1
  llvm.return
}

func.func @wgmma_fence_aligned() {
  nvvm.wgmma.fence.aligned
  return
}

func.func @wgmma_commit_group_sync_aligned() {
  nvvm.wgmma.commit.group.sync.aligned
  return
}


func.func @wgmma_wait_group_sync_aligned() {
  nvvm.wgmma.wait.group.sync.aligned 0
  return
}

func.func @griddepcontrol_wait() {
  nvvm.griddepcontrol wait
  return
}

func.func @griddepcontrol_launch_dependents()
{
  nvvm.griddepcontrol launch_dependents
  return
}

func.func @mapa(%a: !llvm.ptr, %a_shared: !llvm.ptr<3>, %b : i32) {
  %0 = nvvm.mapa %a, %b: !llvm.ptr -> !llvm.ptr
  %1 = nvvm.mapa %a_shared, %b: !llvm.ptr<3> -> !llvm.ptr<7>
  return
}

func.func @match_sync(%val32: i32, %val64: i64, %thread_mask: i32) {
  %0 = nvvm.match.sync any %thread_mask, %val32 : i32 -> i32
  %1 = nvvm.match.sync all %thread_mask, %val32 : i32 -> !llvm.struct<(i32, i1)>
  %2 = nvvm.match.sync any %thread_mask, %val64 : i64 -> i32
  %3 = nvvm.match.sync all %thread_mask, %val64 : i64 -> !llvm.struct<(i32, i1)>
  return 
}

func.func @st_bulk(%addr_gen: !llvm.ptr, %addr_shared: !llvm.ptr<3>, %size: i64) {
  nvvm.st.bulk %addr_gen, size = %size, init = 0 : !llvm.ptr
  nvvm.st.bulk %addr_shared, size = %size, init = 0 : !llvm.ptr<3>
  return
}

func.func @dot_accumulate_4way(%a_vec: vector<4xi8>, %b_vec: vector<4xi8>, %c: i32) {
  %1 = nvvm.dot.accumulate.4way %a_vec <unsigned>, %b_vec <unsigned>, %c: vector<4xi8>, vector<4xi8>
  %3 = nvvm.dot.accumulate.4way %a_vec <signed>, %b_vec <signed>, %c: vector<4xi8>, vector<4xi8>
  return
}

func.func @dot_accumulate_2way(%a_vec: vector<2xi16>, %b_vec: vector<4xi8>, %c: i32) {
  %1 = nvvm.dot.accumulate.2way %a_vec <unsigned>, %b_vec <unsigned>, %c {b_hi = false}: vector<2xi16>, vector<4xi8>
  %3 = nvvm.dot.accumulate.2way %a_vec <signed>, %b_vec <signed>, %c {b_hi = true}: vector<2xi16>, vector<4xi8>
  return
}

func.func @prefetch(%gen_ptr: !llvm.ptr, %local_ptr: !llvm.ptr<5>, %global_ptr: !llvm.ptr<1>, %const_ptr: !llvm.ptr<4>) {
  nvvm.prefetch level = L1, %gen_ptr : !llvm.ptr<0>
  nvvm.prefetch level = L1, %local_ptr : !llvm.ptr<5>
  nvvm.prefetch level = L1, %global_ptr : !llvm.ptr<1>
  nvvm.prefetch level = L2, %gen_ptr : !llvm.ptr<0>
  nvvm.prefetch level = L2, %local_ptr : !llvm.ptr<5>
  nvvm.prefetch level = L2, %global_ptr : !llvm.ptr<1>
  nvvm.prefetch level = L2, evict_priority = evict_last, %global_ptr :
  !llvm.ptr<1>
  nvvm.prefetch level = L2, evict_priority = evict_normal, %global_ptr : !llvm.ptr<1>
  nvvm.prefetch level = L1 uniform, %gen_ptr : !llvm.ptr
  nvvm.prefetch tensormap, %gen_ptr : !llvm.ptr
  nvvm.prefetch tensormap, %const_ptr : !llvm.ptr<4>
  nvvm.prefetch tensormap in_param_space, %gen_ptr : !llvm.ptr
  return
}

func.func @prefetch_tensormap(%gen_ptr: !llvm.ptr, %const_ptr: !llvm.ptr<4>) {
  return
}

func.func private @nvvm_address_space(
    !ptr.ptr<#nvvm.memory_space<global>>,
    !ptr.ptr<#nvvm.memory_space<shared>>,
    !ptr.ptr<#nvvm.memory_space<constant>>,
    !ptr.ptr<#nvvm.memory_space<local>>,
    !ptr.ptr<#nvvm.memory_space<tensor>>,
    !ptr.ptr<#nvvm.memory_space<shared_cluster>>
  ) -> !ptr.ptr<#nvvm.memory_space<generic>>
"#,
            custom: r#"module {
  llvm.func private @mbarrier_init_generic(%arg0: !llvm.ptr) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    nvvm.mbarrier.init %arg0, %0 : !llvm.ptr, i32
    llvm.return
  }
  llvm.func private @mbarrier_init_shared(%arg0: !llvm.ptr<3>) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    nvvm.mbarrier.init %arg0, %0 : !llvm.ptr<3>, i32
    llvm.return
  }
  llvm.func private @mbarrier_inval_generic(%arg0: !llvm.ptr) {
    nvvm.mbarrier.inval %arg0 : !llvm.ptr
    llvm.return
  }
  llvm.func private @mbarrier_inval_shared(%arg0: !llvm.ptr<3>) {
    nvvm.mbarrier.inval %arg0 : !llvm.ptr<3>
    llvm.return
  }
  llvm.func private @mbarrier_arrive(%arg0: !llvm.ptr) {
    %0 = nvvm.mbarrier.arrive %arg0 : !llvm.ptr -> i64
    llvm.return
  }
  llvm.func private @mbarrier_arrive_shared(%arg0: !llvm.ptr<3>) {
    %0 = nvvm.mbarrier.arrive %arg0 : !llvm.ptr<3> -> i64
    llvm.return
  }
  llvm.func private @mbarrier_arrive_nocomplete(%arg0: !llvm.ptr) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    %1 = nvvm.mbarrier.arrive.nocomplete %arg0, %0 : !llvm.ptr, i32 -> i64
    llvm.return
  }
  llvm.func private @mbarrier_arrive_nocomplete_shared(%arg0: !llvm.ptr<3>) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    %1 = nvvm.mbarrier.arrive.nocomplete %arg0, %0 : !llvm.ptr<3>, i32 -> i64
    llvm.return
  }
  llvm.func private @mbarrier_arrive_expect_tx_predicate(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i1) {
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1, predicate = %arg2 : !llvm.ptr<3>, i32, i1
    llvm.return
  }
  func.func @wgmma_fence_aligned() {
    nvvm.wgmma.fence.aligned
    return
  }
  func.func @wgmma_commit_group_sync_aligned() {
    nvvm.wgmma.commit.group.sync.aligned
    return
  }
  func.func @wgmma_wait_group_sync_aligned() {
    nvvm.wgmma.wait.group.sync.aligned 0
    return
  }
  func.func @griddepcontrol_wait() {
    nvvm.griddepcontrol wait
    return
  }
  func.func @griddepcontrol_launch_dependents() {
    nvvm.griddepcontrol launch_dependents
    return
  }
  func.func @mapa(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32) {
    %0 = nvvm.mapa %arg0, %arg2 : !llvm.ptr -> !llvm.ptr
    %1 = nvvm.mapa %arg1, %arg2 : !llvm.ptr<3> -> !llvm.ptr<7>
    return
  }
  func.func @match_sync(%arg0: i32, %arg1: i64, %arg2: i32) {
    %0 = nvvm.match.sync any %arg2, %arg0 : i32 -> i32
    %1 = nvvm.match.sync all %arg2, %arg0 : i32 -> !llvm.struct<(i32, i1)>
    %2 = nvvm.match.sync any %arg2, %arg1 : i64 -> i32
    %3 = nvvm.match.sync all %arg2, %arg1 : i64 -> !llvm.struct<(i32, i1)>
    return
  }
  func.func @st_bulk(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i64) {
    nvvm.st.bulk %arg0, size = %arg2 : !llvm.ptr
    nvvm.st.bulk %arg1, size = %arg2 : !llvm.ptr<3>
    return
  }
  func.func @dot_accumulate_4way(%arg0: vector<4xi8>, %arg1: vector<4xi8>, %arg2: i32) {
    %0 = nvvm.dot.accumulate.4way %arg0 <unsigned>, %arg1 <unsigned>, %arg2 : vector<4xi8>, vector<4xi8>
    %1 = nvvm.dot.accumulate.4way %arg0 <signed>, %arg1 <signed>, %arg2 : vector<4xi8>, vector<4xi8>
    return
  }
  func.func @dot_accumulate_2way(%arg0: vector<2xi16>, %arg1: vector<4xi8>, %arg2: i32) {
    %0 = nvvm.dot.accumulate.2way %arg0 <unsigned>, %arg1 <unsigned>, %arg2 {b_hi = false} : vector<2xi16>, vector<4xi8>
    %1 = nvvm.dot.accumulate.2way %arg0 <signed>, %arg1 <signed>, %arg2 {b_hi = true} : vector<2xi16>, vector<4xi8>
    return
  }
  func.func @prefetch(%arg0: !llvm.ptr, %arg1: !llvm.ptr<5>, %arg2: !llvm.ptr<1>, %arg3: !llvm.ptr<4>) {
    nvvm.prefetch level = L1, %arg0 : !llvm.ptr
    nvvm.prefetch level = L1, %arg1 : !llvm.ptr<5>
    nvvm.prefetch level = L1, %arg2 : !llvm.ptr<1>
    nvvm.prefetch level = L2, %arg0 : !llvm.ptr
    nvvm.prefetch level = L2, %arg1 : !llvm.ptr<5>
    nvvm.prefetch level = L2, %arg2 : !llvm.ptr<1>
    nvvm.prefetch level = L2, evict_priority = evict_last, %arg2 : !llvm.ptr<1>
    nvvm.prefetch level = L2, evict_priority = evict_normal, %arg2 : !llvm.ptr<1>
    nvvm.prefetch level = L1 uniform, %arg0 : !llvm.ptr
    nvvm.prefetch tensormap, %arg0 : !llvm.ptr
    nvvm.prefetch tensormap, %arg3 : !llvm.ptr<4>
    nvvm.prefetch tensormap in_param_space, %arg0 : !llvm.ptr
    return
  }
  func.func @prefetch_tensormap(%arg0: !llvm.ptr, %arg1: !llvm.ptr<4>) {
    return
  }
  func.func private @nvvm_address_space(!ptr.ptr<#nvvm.memory_space<global>>, !ptr.ptr<#nvvm.memory_space<shared>>, !ptr.ptr<#nvvm.memory_space<constant>>, !ptr.ptr<#nvvm.memory_space<local>>, !ptr.ptr<#nvvm.memory_space<tensor>>, !ptr.ptr<#nvvm.memory_space<shared_cluster>>) -> !ptr.ptr<#nvvm.memory_space<generic>>
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_init_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg31: !llvm.ptr):
    %17 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    "nvvm.mbarrier.init"(%arg31, %17) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_init_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg30: !llvm.ptr<3>):
    %16 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    "nvvm.mbarrier.init"(%arg30, %16) : (!llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_inval_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr):
    "nvvm.mbarrier.inval"(%arg29) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_inval_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg28: !llvm.ptr<3>):
    "nvvm.mbarrier.inval"(%arg28) : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_arrive", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg27: !llvm.ptr):
    %15 = "nvvm.mbarrier.arrive"(%arg27) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_arrive_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg26: !llvm.ptr<3>):
    %14 = "nvvm.mbarrier.arrive"(%arg26) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_arrive_nocomplete", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg25: !llvm.ptr):
    %12 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    %13 = "nvvm.mbarrier.arrive.nocomplete"(%arg25, %12) : (!llvm.ptr, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_arrive_nocomplete_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: !llvm.ptr<3>):
    %10 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    %11 = "nvvm.mbarrier.arrive.nocomplete"(%arg24, %10) : (!llvm.ptr<3>, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32, i1)>, linkage = #llvm.linkage<private>, sym_name = "mbarrier_arrive_expect_tx_predicate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg21: !llvm.ptr<3>, %arg22: i32, %arg23: i1):
    "nvvm.mbarrier.arrive.expect_tx"(%arg21, %arg22, %arg23) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "wgmma_fence_aligned"}> ({
    "nvvm.wgmma.fence.aligned"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "wgmma_commit_group_sync_aligned"}> ({
    "nvvm.wgmma.commit.group.sync.aligned"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "wgmma_wait_group_sync_aligned"}> ({
    "nvvm.wgmma.wait.group.sync.aligned"() <{group = 0 : i64}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "griddepcontrol_wait"}> ({
    "nvvm.griddepcontrol"() <{kind = #nvvm<grid_dep_action wait>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "griddepcontrol_launch_dependents"}> ({
    "nvvm.griddepcontrol"() <{kind = #nvvm<grid_dep_action launch_dependents>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<3>, i32) -> (), sym_name = "mapa"}> ({
  ^bb0(%arg18: !llvm.ptr, %arg19: !llvm.ptr<3>, %arg20: i32):
    %8 = "nvvm.mapa"(%arg18, %arg20) : (!llvm.ptr, i32) -> !llvm.ptr
    %9 = "nvvm.mapa"(%arg19, %arg20) : (!llvm.ptr<3>, i32) -> !llvm.ptr<7>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i64, i32) -> (), sym_name = "match_sync"}> ({
  ^bb0(%arg15: i32, %arg16: i64, %arg17: i32):
    %4 = "nvvm.match.sync"(%arg17, %arg15) <{kind = #nvvm<match_sync_kind any>}> : (i32, i32) -> i32
    %5 = "nvvm.match.sync"(%arg17, %arg15) <{kind = #nvvm<match_sync_kind all>}> : (i32, i32) -> !llvm.struct<(i32, i1)>
    %6 = "nvvm.match.sync"(%arg17, %arg16) <{kind = #nvvm<match_sync_kind any>}> : (i32, i64) -> i32
    %7 = "nvvm.match.sync"(%arg17, %arg16) <{kind = #nvvm<match_sync_kind all>}> : (i32, i64) -> !llvm.struct<(i32, i1)>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<3>, i64) -> (), sym_name = "st_bulk"}> ({
  ^bb0(%arg12: !llvm.ptr, %arg13: !llvm.ptr<3>, %arg14: i64):
    "nvvm.st.bulk"(%arg12, %arg14) <{initVal = 0 : i64}> : (!llvm.ptr, i64) -> ()
    "nvvm.st.bulk"(%arg13, %arg14) <{initVal = 0 : i64}> : (!llvm.ptr<3>, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>, i32) -> (), sym_name = "dot_accumulate_4way"}> ({
  ^bb0(%arg9: vector<4xi8>, %arg10: vector<4xi8>, %arg11: i32):
    %2 = "nvvm.dot.accumulate.4way"(%arg9, %arg10, %arg11) <{a_type = #nvvm.dot_accumulate_type<unsigned>, b_type = #nvvm.dot_accumulate_type<unsigned>}> : (vector<4xi8>, vector<4xi8>, i32) -> i32
    %3 = "nvvm.dot.accumulate.4way"(%arg9, %arg10, %arg11) <{a_type = #nvvm.dot_accumulate_type<signed>, b_type = #nvvm.dot_accumulate_type<signed>}> : (vector<4xi8>, vector<4xi8>, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi16>, vector<4xi8>, i32) -> (), sym_name = "dot_accumulate_2way"}> ({
  ^bb0(%arg6: vector<2xi16>, %arg7: vector<4xi8>, %arg8: i32):
    %0 = "nvvm.dot.accumulate.2way"(%arg6, %arg7, %arg8) <{a_type = #nvvm.dot_accumulate_type<unsigned>, b_hi = false, b_type = #nvvm.dot_accumulate_type<unsigned>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    %1 = "nvvm.dot.accumulate.2way"(%arg6, %arg7, %arg8) <{a_type = #nvvm.dot_accumulate_type<signed>, b_hi = true, b_type = #nvvm.dot_accumulate_type<signed>}> : (vector<2xi16>, vector<4xi8>, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<5>, !llvm.ptr<1>, !llvm.ptr<4>) -> (), sym_name = "prefetch"}> ({
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr<5>, %arg4: !llvm.ptr<1>, %arg5: !llvm.ptr<4>):
    "nvvm.prefetch"(%arg2) <{cacheLevel = #nvvm<prefetch_cache_level L1>}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg3) <{cacheLevel = #nvvm<prefetch_cache_level L1>}> : (!llvm.ptr<5>) -> ()
    "nvvm.prefetch"(%arg4) <{cacheLevel = #nvvm<prefetch_cache_level L1>}> : (!llvm.ptr<1>) -> ()
    "nvvm.prefetch"(%arg2) <{cacheLevel = #nvvm<prefetch_cache_level L2>}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg3) <{cacheLevel = #nvvm<prefetch_cache_level L2>}> : (!llvm.ptr<5>) -> ()
    "nvvm.prefetch"(%arg4) <{cacheLevel = #nvvm<prefetch_cache_level L2>}> : (!llvm.ptr<1>) -> ()
    "nvvm.prefetch"(%arg4) <{cacheLevel = #nvvm<prefetch_cache_level L2>, evictPriority = #nvvm<cache_eviction_priority evict_last>}> : (!llvm.ptr<1>) -> ()
    "nvvm.prefetch"(%arg4) <{cacheLevel = #nvvm<prefetch_cache_level L2>, evictPriority = #nvvm<cache_eviction_priority evict_normal>}> : (!llvm.ptr<1>) -> ()
    "nvvm.prefetch"(%arg2) <{cacheLevel = #nvvm<prefetch_cache_level L1>, uniform}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg2) <{tensormap}> : (!llvm.ptr) -> ()
    "nvvm.prefetch"(%arg5) <{tensormap}> : (!llvm.ptr<4>) -> ()
    "nvvm.prefetch"(%arg2) <{in_param_space, tensormap}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<4>) -> (), sym_name = "prefetch_tensormap"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<4>):
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!ptr.ptr<#nvvm.memory_space<global>>, !ptr.ptr<#nvvm.memory_space<shared>>, !ptr.ptr<#nvvm.memory_space<constant>>, !ptr.ptr<#nvvm.memory_space<local>>, !ptr.ptr<#nvvm.memory_space<tensor>>, !ptr.ptr<#nvvm.memory_space<shared_cluster>>) -> !ptr.ptr<#nvvm.memory_space<generic>>, sym_name = "nvvm_address_space", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_2 {
            input: r#"// Same below, but using the `ConvertToLLVMPatternInterface` entry point
// and the generic `convert-to-llvm` pass.

llvm.func @init_mbarrier(%barrier_gen : !llvm.ptr, %barrier : !llvm.ptr<3>, %count : i32, %pred : i1) {
  nvvm.mbarrier.init %barrier, %count, predicate = %pred : !llvm.ptr<3>, i32, i1 
  nvvm.mbarrier.init %barrier_gen, %count, predicate = %pred : !llvm.ptr, i32, i1
  llvm.return
}

llvm.func @init_mbarrier_arrive_expect_tx(%barrier : !llvm.ptr<3>, %txcount : i32, %pred : i1) {
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount, predicate = %pred : !llvm.ptr<3>, i32, i1 
  llvm.return
}

llvm.func @init_mbarrier_arrive_expect_tx_generic(%barrier : !llvm.ptr, %txcount : i32, %pred : i1) {
  nvvm.mbarrier.arrive.expect_tx %barrier, %txcount, predicate = %pred : !llvm.ptr, i32, i1 
  llvm.return
}

llvm.func @init_mbarrier_try_wait_shared(%barrier : !llvm.ptr<3>, %ticks : i32, %phase : i32) {
   nvvm.mbarrier.try_wait.parity %barrier, %phase, %ticks : !llvm.ptr<3>, i32, i32
  llvm.return
}

llvm.func @init_mbarrier_try_wait(%barrier : !llvm.ptr, %ticks : i32, %phase : i32){
  nvvm.mbarrier.try_wait.parity %barrier, %phase, %ticks : !llvm.ptr, i32, i32
  llvm.return
}

func.func @async_cp(%dst: !llvm.ptr<3>, %src: !llvm.ptr<1>) {
  nvvm.cp.async.shared.global %dst, %src, 16, cache = ca : !llvm.ptr<3>, !llvm.ptr<1>
  nvvm.cp.async.shared.global %dst, %src, 16, cache = cg : !llvm.ptr<3>, !llvm.ptr<1>
  return
}

func.func @async_cp_zfill(%dst: !llvm.ptr<3>, %src: !llvm.ptr<1>, %cpSize: i32) {
  nvvm.cp.async.shared.global %dst, %src, 16, cache = cg, %cpSize : !llvm.ptr<3>, !llvm.ptr<1>, i32
  nvvm.cp.async.shared.global %dst, %src, 4, cache = ca, %cpSize : !llvm.ptr<3>, !llvm.ptr<1>, i32
  return
}

func.func @cp_async_mbarrier_arrive(%bar_shared: !llvm.ptr<3>, %bar_gen: !llvm.ptr) {
  nvvm.cp.async.mbarrier.arrive %bar_gen : !llvm.ptr
  nvvm.cp.async.mbarrier.arrive %bar_gen {noinc = true} : !llvm.ptr
  nvvm.cp.async.mbarrier.arrive %bar_shared : !llvm.ptr<3>
  nvvm.cp.async.mbarrier.arrive %bar_shared {noinc = true} : !llvm.ptr<3>
  llvm.return
}

func.func @tma_load_3d_all(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %off0: i16, %off1: i16, %ctamask : i16, %cacheHint : i64, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0,%crd1,%crd2] im2col[%off0] multicast_mask = %ctamask l2_cache_hint = %cacheHint predicate = %p {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_4d_all(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %off0: i16, %off1: i16, %ctamask : i16, %cacheHint : i64, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0,%crd1,%crd2,%crd3] im2col[%off0,%off1] multicast_mask = %ctamask l2_cache_hint = %cacheHint predicate = %p {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_5d_all(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %crd4: i32, %off0: i16, %off1: i16, %off2: i16, %ctamask : i16, %cacheHint : i64, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0,%crd1,%crd2,%crd3,%crd4] im2col[%off0,%off1,%off2] multicast_mask = %ctamask l2_cache_hint = %cacheHint predicate = %p {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_1d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0] predicate=%p : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_2d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor, %barrier, box[%crd0,%crd1] predicate=%p  : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_3d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0,%crd1,%crd2] predicate=%p : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_4d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0,%crd1,%crd2,%crd3] predicate=%p  : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_5d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %crd4: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0,%crd1,%crd2,%crd3,%crd4] predicate=%p  : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_multicast1d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %multicastMask : i16, %crd0: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box [%crd0] multicast_mask = %multicastMask predicate=%p : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_multicast2d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %multicastMask : i16, %crd0: i32, %crd1: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box [%crd0,%crd1] multicast_mask = %multicastMask  predicate=%p  : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_multicast3d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %multicastMask : i16, %crd0: i32, %crd1: i32, %crd2: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box [%crd0,%crd1,%crd2] multicast_mask = %multicastMask  predicate=%p  : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_multicast4d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %multicastMask : i16, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box [%crd0,%crd1,%crd2,%crd3] multicast_mask = %multicastMask predicate=%p  : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_load_multicast5d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %multicastMask : i16, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %crd4: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box [%crd0,%crd1,%crd2,%crd3,%crd4] multicast_mask = %multicastMask predicate=%p  : !llvm.ptr<7>, !llvm.ptr
  return
}

func.func @tma_store_1d(%tmaDescriptor: !llvm.ptr, %src : !llvm.ptr<3>, %crd0: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.global.shared.cta %tmaDescriptor, %src, box[%crd0], predicate=%p : !llvm.ptr, !llvm.ptr<3>
  return
}

func.func @tma_store_2d(%tmaDescriptor: !llvm.ptr, %src : !llvm.ptr<3>, %crd0: i32, %crd1: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.global.shared.cta %tmaDescriptor, %src, box[%crd0,%crd1], predicate=%p : !llvm.ptr, !llvm.ptr<3>
  return
}

func.func @tma_store_3d(%tmaDescriptor: !llvm.ptr, %src : !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.global.shared.cta %tmaDescriptor, %src, box[%crd0,%crd1,%crd2], predicate=%p : !llvm.ptr, !llvm.ptr<3>
  return
}

func.func @tma_store_4d(%tmaDescriptor: !llvm.ptr, %src : !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.global.shared.cta %tmaDescriptor, %src, box[%crd0,%crd1,%crd2,%crd3], predicate=%p : !llvm.ptr, !llvm.ptr<3>
  return
}

func.func @tma_store_5d(%tmaDescriptor: !llvm.ptr, %src : !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %crd4: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.global.shared.cta %tmaDescriptor, %src, box[%crd0,%crd1,%crd2,%crd3,%crd4], predicate=%p : !llvm.ptr, !llvm.ptr<3>
  return
}

func.func @wgmma_execute() {  
  nvvm.wgmma.fence.aligned
  nvvm.wgmma.commit.group.sync.aligned
  nvvm.wgmma.wait.group.sync.aligned 0
  

  nvvm.wgmma.fence.aligned
  nvvm.wgmma.commit.group.sync.aligned
  nvvm.wgmma.wait.group.sync.aligned 5
  return
}
"#,
            custom: r#"module {
  llvm.func @init_mbarrier(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i1) {
    nvvm.mbarrier.init %arg1, %arg2, predicate = %arg3 : !llvm.ptr<3>, i32, i1
    nvvm.mbarrier.init %arg0, %arg2, predicate = %arg3 : !llvm.ptr, i32, i1
    llvm.return
  }
  llvm.func @init_mbarrier_arrive_expect_tx(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i1) {
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1, predicate = %arg2 : !llvm.ptr<3>, i32, i1
    llvm.return
  }
  llvm.func @init_mbarrier_arrive_expect_tx_generic(%arg0: !llvm.ptr, %arg1: i32, %arg2: i1) {
    nvvm.mbarrier.arrive.expect_tx %arg0, %arg1, predicate = %arg2 : !llvm.ptr, i32, i1
    llvm.return
  }
  llvm.func @init_mbarrier_try_wait_shared(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i32) {
    nvvm.mbarrier.try_wait.parity %arg0, %arg2, %arg1 : !llvm.ptr<3>, i32, i32
    llvm.return
  }
  llvm.func @init_mbarrier_try_wait(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    nvvm.mbarrier.try_wait.parity %arg0, %arg2, %arg1 : !llvm.ptr, i32, i32
    llvm.return
  }
  func.func @async_cp(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>) {
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = ca : !llvm.ptr<3>, !llvm.ptr<1>
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = cg : !llvm.ptr<3>, !llvm.ptr<1>
    return
  }
  func.func @async_cp_zfill(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>, %arg2: i32) {
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = cg, %arg2 : !llvm.ptr<3>, !llvm.ptr<1>, i32
    nvvm.cp.async.shared.global %arg0, %arg1, 4, cache = ca, %arg2 : !llvm.ptr<3>, !llvm.ptr<1>, i32
    return
  }
  func.func @cp_async_mbarrier_arrive(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr) {
    nvvm.cp.async.mbarrier.arrive %arg1 : !llvm.ptr
    nvvm.cp.async.mbarrier.arrive %arg1 {noinc = true} : !llvm.ptr
    nvvm.cp.async.mbarrier.arrive %arg0 : !llvm.ptr<3>
    nvvm.cp.async.mbarrier.arrive %arg0 {noinc = true} : !llvm.ptr<3>
    llvm.return
  }
  func.func @tma_load_3d_all(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i16, %arg10: i64, %arg11: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4, %arg5] im2col[%arg7] multicast_mask = %arg9 l2_cache_hint = %arg10 predicate = %arg11 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_4d_all(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i16, %arg10: i64, %arg11: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4, %arg5, %arg6] im2col[%arg7, %arg8] multicast_mask = %arg9 l2_cache_hint = %arg10 predicate = %arg11 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_5d_all(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i16, %arg9: i16, %arg10: i16, %arg11: i16, %arg12: i64, %arg13: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4, %arg5, %arg6, %arg7] im2col[%arg8, %arg9, %arg10] multicast_mask = %arg11 l2_cache_hint = %arg12 predicate = %arg13 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_1d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] predicate = %arg4 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_2d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4] predicate = %arg5 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_3d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4, %arg5] predicate = %arg6 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_4d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4, %arg5, %arg6] predicate = %arg7 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_5d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4, %arg5, %arg6, %arg7] predicate = %arg8 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_multicast1d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i16, %arg4: i32, %arg5: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg4] multicast_mask = %arg3 predicate = %arg5 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_multicast2d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i16, %arg4: i32, %arg5: i32, %arg6: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg4, %arg5] multicast_mask = %arg3 predicate = %arg6 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_multicast3d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i16, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg4, %arg5, %arg6] multicast_mask = %arg3 predicate = %arg7 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_multicast4d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i16, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg4, %arg5, %arg6, %arg7] multicast_mask = %arg3 predicate = %arg8 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_load_multicast5d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i16, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg4, %arg5, %arg6, %arg7, %arg8] multicast_mask = %arg3 predicate = %arg9 : !llvm.ptr<7>, !llvm.ptr
    return
  }
  func.func @tma_store_1d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i1) {
    nvvm.cp.async.bulk.tensor.global.shared.cta %arg0, %arg1, box[%arg2], predicate = %arg3 : !llvm.ptr, <3>
    return
  }
  func.func @tma_store_2d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i1) {
    nvvm.cp.async.bulk.tensor.global.shared.cta %arg0, %arg1, box[%arg2, %arg3], predicate = %arg4 : !llvm.ptr, <3>
    return
  }
  func.func @tma_store_3d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i1) {
    nvvm.cp.async.bulk.tensor.global.shared.cta %arg0, %arg1, box[%arg2, %arg3, %arg4], predicate = %arg5 : !llvm.ptr, <3>
    return
  }
  func.func @tma_store_4d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i1) {
    nvvm.cp.async.bulk.tensor.global.shared.cta %arg0, %arg1, box[%arg2, %arg3, %arg4, %arg5], predicate = %arg6 : !llvm.ptr, <3>
    return
  }
  func.func @tma_store_5d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1) {
    nvvm.cp.async.bulk.tensor.global.shared.cta %arg0, %arg1, box[%arg2, %arg3, %arg4, %arg5, %arg6], predicate = %arg7 : !llvm.ptr, <3>
    return
  }
  func.func @wgmma_execute() {
    nvvm.wgmma.fence.aligned
    nvvm.wgmma.commit.group.sync.aligned
    nvvm.wgmma.wait.group.sync.aligned 0
    nvvm.wgmma.fence.aligned
    nvvm.wgmma.commit.group.sync.aligned
    nvvm.wgmma.wait.group.sync.aligned 5
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<3>, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "init_mbarrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg162: !llvm.ptr, %arg163: !llvm.ptr<3>, %arg164: i32, %arg165: i1):
    "nvvm.mbarrier.init"(%arg163, %arg164, %arg165) : (!llvm.ptr<3>, i32, i1) -> ()
    "nvvm.mbarrier.init"(%arg162, %arg164, %arg165) : (!llvm.ptr, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "init_mbarrier_arrive_expect_tx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg159: !llvm.ptr<3>, %arg160: i32, %arg161: i1):
    "nvvm.mbarrier.arrive.expect_tx"(%arg159, %arg160, %arg161) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "init_mbarrier_arrive_expect_tx_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg156: !llvm.ptr, %arg157: i32, %arg158: i1):
    "nvvm.mbarrier.arrive.expect_tx"(%arg156, %arg157, %arg158) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "init_mbarrier_try_wait_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg153: !llvm.ptr<3>, %arg154: i32, %arg155: i32):
    "nvvm.mbarrier.try_wait.parity"(%arg153, %arg155, %arg154) : (!llvm.ptr<3>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "init_mbarrier_try_wait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg150: !llvm.ptr, %arg151: i32, %arg152: i32):
    "nvvm.mbarrier.try_wait.parity"(%arg150, %arg152, %arg151) : (!llvm.ptr, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<1>) -> (), sym_name = "async_cp"}> ({
  ^bb0(%arg148: !llvm.ptr<3>, %arg149: !llvm.ptr<1>):
    "nvvm.cp.async.shared.global"(%arg148, %arg149) <{modifier = #nvvm<load_cache_modifier ca>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>) -> ()
    "nvvm.cp.async.shared.global"(%arg148, %arg149) <{modifier = #nvvm<load_cache_modifier cg>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<1>, i32) -> (), sym_name = "async_cp_zfill"}> ({
  ^bb0(%arg145: !llvm.ptr<3>, %arg146: !llvm.ptr<1>, %arg147: i32):
    "nvvm.cp.async.shared.global"(%arg145, %arg146, %arg147) <{modifier = #nvvm<load_cache_modifier cg>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>, i32) -> ()
    "nvvm.cp.async.shared.global"(%arg145, %arg146, %arg147) <{modifier = #nvvm<load_cache_modifier ca>, size = 4 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr) -> (), sym_name = "cp_async_mbarrier_arrive"}> ({
  ^bb0(%arg143: !llvm.ptr<3>, %arg144: !llvm.ptr):
    "nvvm.cp.async.mbarrier.arrive"(%arg144) <{noinc = false}> : (!llvm.ptr) -> ()
    "nvvm.cp.async.mbarrier.arrive"(%arg144) <{noinc = true}> : (!llvm.ptr) -> ()
    "nvvm.cp.async.mbarrier.arrive"(%arg143) <{noinc = false}> : (!llvm.ptr<3>) -> ()
    "nvvm.cp.async.mbarrier.arrive"(%arg143) <{noinc = true}> : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i32, i32, i16, i16, i16, i64, i1) -> (), sym_name = "tma_load_3d_all"}> ({
  ^bb0(%arg131: !llvm.ptr, %arg132: !llvm.ptr<7>, %arg133: !llvm.ptr<3>, %arg134: i32, %arg135: i32, %arg136: i32, %arg137: i32, %arg138: i16, %arg139: i16, %arg140: i16, %arg141: i64, %arg142: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg132, %arg131, %arg134, %arg135, %arg136, %arg133, %arg138, %arg140, %arg141, %arg142) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 1, 3, 1, 1, 1, 1, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, !llvm.ptr<3>, i16, i16, i64, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i32, i32, i16, i16, i16, i64, i1) -> (), sym_name = "tma_load_4d_all"}> ({
  ^bb0(%arg119: !llvm.ptr, %arg120: !llvm.ptr<7>, %arg121: !llvm.ptr<3>, %arg122: i32, %arg123: i32, %arg124: i32, %arg125: i32, %arg126: i16, %arg127: i16, %arg128: i16, %arg129: i64, %arg130: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg120, %arg119, %arg122, %arg123, %arg124, %arg125, %arg121, %arg126, %arg127, %arg128, %arg129, %arg130) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 1, 4, 1, 2, 1, 1, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, i32, !llvm.ptr<3>, i16, i16, i16, i64, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i32, i32, i32, i16, i16, i16, i16, i64, i1) -> (), sym_name = "tma_load_5d_all"}> ({
  ^bb0(%arg105: !llvm.ptr, %arg106: !llvm.ptr<7>, %arg107: !llvm.ptr<3>, %arg108: i32, %arg109: i32, %arg110: i32, %arg111: i32, %arg112: i32, %arg113: i16, %arg114: i16, %arg115: i16, %arg116: i16, %arg117: i64, %arg118: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg106, %arg105, %arg108, %arg109, %arg110, %arg111, %arg112, %arg107, %arg113, %arg114, %arg115, %arg116, %arg117, %arg118) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 1, 5, 1, 3, 1, 1, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, i32, i32, !llvm.ptr<3>, i16, i16, i16, i16, i64, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i1) -> (), sym_name = "tma_load_1d"}> ({
  ^bb0(%arg100: !llvm.ptr, %arg101: !llvm.ptr<7>, %arg102: !llvm.ptr<3>, %arg103: i32, %arg104: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg101, %arg100, %arg103, %arg102, %arg104) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i1) -> (), sym_name = "tma_load_2d"}> ({
  ^bb0(%arg94: !llvm.ptr, %arg95: !llvm.ptr<7>, %arg96: !llvm.ptr<3>, %arg97: i32, %arg98: i32, %arg99: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg95, %arg94, %arg97, %arg98, %arg96, %arg99) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 0, 0, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, !llvm.ptr<3>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i32, i1) -> (), sym_name = "tma_load_3d"}> ({
  ^bb0(%arg87: !llvm.ptr, %arg88: !llvm.ptr<7>, %arg89: !llvm.ptr<3>, %arg90: i32, %arg91: i32, %arg92: i32, %arg93: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg88, %arg87, %arg90, %arg91, %arg92, %arg89, %arg93) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 3, 1, 0, 0, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, !llvm.ptr<3>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i32, i32, i1) -> (), sym_name = "tma_load_4d"}> ({
  ^bb0(%arg79: !llvm.ptr, %arg80: !llvm.ptr<7>, %arg81: !llvm.ptr<3>, %arg82: i32, %arg83: i32, %arg84: i32, %arg85: i32, %arg86: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg80, %arg79, %arg82, %arg83, %arg84, %arg85, %arg81, %arg86) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 4, 1, 0, 0, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, i32, !llvm.ptr<3>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i32, i32, i32, i1) -> (), sym_name = "tma_load_5d"}> ({
  ^bb0(%arg70: !llvm.ptr, %arg71: !llvm.ptr<7>, %arg72: !llvm.ptr<3>, %arg73: i32, %arg74: i32, %arg75: i32, %arg76: i32, %arg77: i32, %arg78: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg71, %arg70, %arg73, %arg74, %arg75, %arg76, %arg77, %arg72, %arg78) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 5, 1, 0, 0, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, i32, i32, !llvm.ptr<3>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i16, i32, i1) -> (), sym_name = "tma_load_multicast1d"}> ({
  ^bb0(%arg64: !llvm.ptr, %arg65: !llvm.ptr<7>, %arg66: !llvm.ptr<3>, %arg67: i16, %arg68: i32, %arg69: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg65, %arg64, %arg68, %arg66, %arg67, %arg69) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i16, i32, i32, i1) -> (), sym_name = "tma_load_multicast2d"}> ({
  ^bb0(%arg57: !llvm.ptr, %arg58: !llvm.ptr<7>, %arg59: !llvm.ptr<3>, %arg60: i16, %arg61: i32, %arg62: i32, %arg63: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg58, %arg57, %arg61, %arg62, %arg59, %arg60, %arg63) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1, 0, 1, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, !llvm.ptr<3>, i16, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i16, i32, i32, i32, i1) -> (), sym_name = "tma_load_multicast3d"}> ({
  ^bb0(%arg49: !llvm.ptr, %arg50: !llvm.ptr<7>, %arg51: !llvm.ptr<3>, %arg52: i16, %arg53: i32, %arg54: i32, %arg55: i32, %arg56: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg50, %arg49, %arg53, %arg54, %arg55, %arg51, %arg52, %arg56) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 3, 1, 0, 1, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, !llvm.ptr<3>, i16, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i16, i32, i32, i32, i32, i1) -> (), sym_name = "tma_load_multicast4d"}> ({
  ^bb0(%arg40: !llvm.ptr, %arg41: !llvm.ptr<7>, %arg42: !llvm.ptr<3>, %arg43: i16, %arg44: i32, %arg45: i32, %arg46: i32, %arg47: i32, %arg48: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg41, %arg40, %arg44, %arg45, %arg46, %arg47, %arg42, %arg43, %arg48) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 4, 1, 0, 1, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, i32, !llvm.ptr<3>, i16, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i16, i32, i32, i32, i32, i32, i1) -> (), sym_name = "tma_load_multicast5d"}> ({
  ^bb0(%arg30: !llvm.ptr, %arg31: !llvm.ptr<7>, %arg32: !llvm.ptr<3>, %arg33: i16, %arg34: i32, %arg35: i32, %arg36: i32, %arg37: i32, %arg38: i32, %arg39: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg31, %arg30, %arg34, %arg35, %arg36, %arg37, %arg38, %arg32, %arg33, %arg39) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 5, 1, 0, 1, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, i32, i32, !llvm.ptr<3>, i16, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<3>, i32, i1) -> (), sym_name = "tma_store_1d"}> ({
  ^bb0(%arg26: !llvm.ptr, %arg27: !llvm.ptr<3>, %arg28: i32, %arg29: i1):
    "nvvm.cp.async.bulk.tensor.global.shared.cta"(%arg26, %arg27, %arg28, %arg29) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 0, 1>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<3>, i32, i32, i1) -> (), sym_name = "tma_store_2d"}> ({
  ^bb0(%arg21: !llvm.ptr, %arg22: !llvm.ptr<3>, %arg23: i32, %arg24: i32, %arg25: i1):
    "nvvm.cp.async.bulk.tensor.global.shared.cta"(%arg21, %arg22, %arg23, %arg24, %arg25) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0, 1>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<3>, i32, i32, i32, i1) -> (), sym_name = "tma_store_3d"}> ({
  ^bb0(%arg15: !llvm.ptr, %arg16: !llvm.ptr<3>, %arg17: i32, %arg18: i32, %arg19: i32, %arg20: i1):
    "nvvm.cp.async.bulk.tensor.global.shared.cta"(%arg15, %arg16, %arg17, %arg18, %arg19, %arg20) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 3, 0, 1>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i32, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<3>, i32, i32, i32, i32, i1) -> (), sym_name = "tma_store_4d"}> ({
  ^bb0(%arg8: !llvm.ptr, %arg9: !llvm.ptr<3>, %arg10: i32, %arg11: i32, %arg12: i32, %arg13: i32, %arg14: i1):
    "nvvm.cp.async.bulk.tensor.global.shared.cta"(%arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 4, 0, 1>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i32, i32, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<3>, i32, i32, i32, i32, i32, i1) -> (), sym_name = "tma_store_5d"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i1):
    "nvvm.cp.async.bulk.tensor.global.shared.cta"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 5, 0, 1>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i32, i32, i32, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "wgmma_execute"}> ({
    "nvvm.wgmma.fence.aligned"() : () -> ()
    "nvvm.wgmma.commit.group.sync.aligned"() : () -> ()
    "nvvm.wgmma.wait.group.sync.aligned"() <{group = 0 : i64}> : () -> ()
    "nvvm.wgmma.fence.aligned"() : () -> ()
    "nvvm.wgmma.commit.group.sync.aligned"() : () -> ()
    "nvvm.wgmma.wait.group.sync.aligned"() <{group = 5 : i64}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_3 {
            input: r#"llvm.func @llvm_nvvm_fence_sc_cluster() {
  nvvm.fence.sc.cluster
  llvm.return
}

llvm.func @nvvm_fence_sync_restrict() {
  nvvm.fence.sync_restrict {order = #nvvm.mem_order<acquire>}
  nvvm.fence.sync_restrict {order = #nvvm.mem_order<release>}
  llvm.return
}

llvm.func @fence_mbarrier_init() {
  nvvm.fence.mbarrier.init
  llvm.return
}

llvm.func @nvvm_fence_proxy() {
  nvvm.fence.proxy {kind = #nvvm.proxy_kind<alias>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.global>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cta>}

  nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cluster>}
  llvm.return
}

llvm.func @nvvm_fence_proxy_sync_restrict() {
  nvvm.fence.proxy.sync_restrict {order = #nvvm.mem_order<acquire>}
  nvvm.fence.proxy.sync_restrict {order = #nvvm.mem_order<release>}
  llvm.return
}

llvm.func @nvvm_fence_proxy_tensormap_generic_release() {
  nvvm.fence.proxy.release #nvvm.mem_scope<cta>

  nvvm.fence.proxy.release #nvvm.mem_scope<cluster>

  nvvm.fence.proxy.release #nvvm.mem_scope<gpu>

  nvvm.fence.proxy.release #nvvm.mem_scope<sys>
  llvm.return
}

llvm.func @nvvm_fence_proxy_tensormap_generic_acquire(%addr : !llvm.ptr) {
  %c128 = llvm.mlir.constant(128) : i32
  nvvm.fence.proxy.acquire #nvvm.mem_scope<cta> %addr, %c128

  nvvm.fence.proxy.acquire #nvvm.mem_scope<cluster> %addr, %c128

  nvvm.fence.proxy.acquire #nvvm.mem_scope<gpu> %addr, %c128

  nvvm.fence.proxy.acquire #nvvm.mem_scope<sys> %addr, %c128
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_fence_sc_cluster() {
    nvvm.fence.sc.cluster
    llvm.return
  }
  llvm.func @nvvm_fence_sync_restrict() {
    nvvm.fence.sync_restrict {order = #nvvm.mem_order<acquire>}
    nvvm.fence.sync_restrict {order = #nvvm.mem_order<release>}
    llvm.return
  }
  llvm.func @fence_mbarrier_init() {
    nvvm.fence.mbarrier.init
    llvm.return
  }
  llvm.func @nvvm_fence_proxy() {
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<alias>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.global>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cta>}
    nvvm.fence.proxy {kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cluster>}
    llvm.return
  }
  llvm.func @nvvm_fence_proxy_sync_restrict() {
    nvvm.fence.proxy.sync_restrict {order = #nvvm.mem_order<acquire>}
    nvvm.fence.proxy.sync_restrict {order = #nvvm.mem_order<release>}
    llvm.return
  }
  llvm.func @nvvm_fence_proxy_tensormap_generic_release() {
    nvvm.fence.proxy.release <cta>
    nvvm.fence.proxy.release <cluster>
    nvvm.fence.proxy.release <gpu>
    nvvm.fence.proxy.release <sys>
    llvm.return
  }
  llvm.func @nvvm_fence_proxy_tensormap_generic_acquire(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(128 : i64) : i32
    nvvm.fence.proxy.acquire <cta> %arg0, %0
    nvvm.fence.proxy.acquire <cluster> %arg0, %0
    nvvm.fence.proxy.acquire <gpu> %arg0, %0
    nvvm.fence.proxy.acquire <sys> %arg0, %0
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_fence_sc_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.fence.sc.cluster"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_fence_sync_restrict", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.fence.sync_restrict"() <{order = #nvvm.mem_order<acquire>}> : () -> ()
    "nvvm.fence.sync_restrict"() <{order = #nvvm.mem_order<release>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "fence_mbarrier_init", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.fence.mbarrier.init"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_fence_proxy", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<alias>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async.global>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cta>}> : () -> ()
    "nvvm.fence.proxy"() <{kind = #nvvm.proxy_kind<async.shared>, space = #nvvm.shared_space<cluster>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_fence_proxy_sync_restrict", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.fence.proxy.sync_restrict"() <{fromProxy = #nvvm.proxy_kind<generic>, order = #nvvm.mem_order<acquire>, toProxy = #nvvm.proxy_kind<async>}> : () -> ()
    "nvvm.fence.proxy.sync_restrict"() <{fromProxy = #nvvm.proxy_kind<generic>, order = #nvvm.mem_order<release>, toProxy = #nvvm.proxy_kind<async>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_fence_proxy_tensormap_generic_release", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.fence.proxy.release"() <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<cta>, toProxy = #nvvm.proxy_kind<tensormap>}> : () -> ()
    "nvvm.fence.proxy.release"() <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<cluster>, toProxy = #nvvm.proxy_kind<tensormap>}> : () -> ()
    "nvvm.fence.proxy.release"() <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<gpu>, toProxy = #nvvm.proxy_kind<tensormap>}> : () -> ()
    "nvvm.fence.proxy.release"() <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<sys>, toProxy = #nvvm.proxy_kind<tensormap>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_fence_proxy_tensormap_generic_acquire", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 128 : i64}> : () -> i32
    "nvvm.fence.proxy.acquire"(%arg0, %0) <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<cta>, toProxy = #nvvm.proxy_kind<tensormap>}> : (!llvm.ptr, i32) -> ()
    "nvvm.fence.proxy.acquire"(%arg0, %0) <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<cluster>, toProxy = #nvvm.proxy_kind<tensormap>}> : (!llvm.ptr, i32) -> ()
    "nvvm.fence.proxy.acquire"(%arg0, %0) <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<gpu>, toProxy = #nvvm.proxy_kind<tensormap>}> : (!llvm.ptr, i32) -> ()
    "nvvm.fence.proxy.acquire"(%arg0, %0) <{fromProxy = #nvvm.proxy_kind<generic>, scope = #nvvm.mem_scope<sys>, toProxy = #nvvm.proxy_kind<tensormap>}> : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_4 {
            input: r#"llvm.func @mbarrier_arrive_drop_generic(%barrier: !llvm.ptr, %count : i32) {
  %0 = nvvm.mbarrier.arrive_drop %barrier : !llvm.ptr  -> i64
  %1 = nvvm.mbarrier.arrive_drop %barrier, %count : !llvm.ptr  -> i64
  %2 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr  -> i64
  %3 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr  -> i64

  %4 = nvvm.mbarrier.arrive_drop %barrier {relaxed = true} : !llvm.ptr  -> i64
  %5 = nvvm.mbarrier.arrive_drop %barrier, %count {relaxed = true} : !llvm.ptr  -> i64
  %6 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr  -> i64
  %7 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr  -> i64
  llvm.return
}

llvm.func @mbarrier_arrive_drop_shared(%barrier: !llvm.ptr<3>, %count : i32) {
  %0 = nvvm.mbarrier.arrive_drop %barrier : !llvm.ptr<3>  -> i64
  %1 = nvvm.mbarrier.arrive_drop %barrier, %count : !llvm.ptr<3>  -> i64
  %2 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<3>  -> i64
  %3 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>  -> i64

  %4 = nvvm.mbarrier.arrive_drop %barrier {relaxed = true} : !llvm.ptr<3>  -> i64
  %5 = nvvm.mbarrier.arrive_drop %barrier, %count {relaxed = true} : !llvm.ptr<3>  -> i64
  %6 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr<3>  -> i64
  %7 = nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr<3>  -> i64
  llvm.return
}

llvm.func @mbarrier_arrive_drop_shared_cluster(%barrier: !llvm.ptr<7>, %count : i32) {
  nvvm.mbarrier.arrive_drop %barrier : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>

  nvvm.mbarrier.arrive_drop %barrier {relaxed = true} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {relaxed = true} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr<7>
  nvvm.mbarrier.arrive_drop %barrier, %count {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr<7>
  llvm.return
}

llvm.func @mbarrier_arrive_drop_nocomplete(%barrier: !llvm.ptr) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  %0 = nvvm.mbarrier.arrive_drop.nocomplete %barrier, %count : !llvm.ptr, i32 -> i64
  llvm.return
}

llvm.func @mbarrier_arrive_drop_nocomplete_shared(%barrier: !llvm.ptr<3>) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  %0 = nvvm.mbarrier.arrive_drop.nocomplete %barrier, %count : !llvm.ptr<3>, i32  -> i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_arrive_drop_generic(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = nvvm.mbarrier.arrive_drop %arg0 : !llvm.ptr -> i64
    %1 = nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr -> i64
    %2 = nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr -> i64
    %3 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr -> i64
    %4 = nvvm.mbarrier.arrive_drop %arg0 {relaxed = true} : !llvm.ptr -> i64
    %5 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr -> i64
    %6 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr -> i64
    %7 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr -> i64
    llvm.return
  }
  llvm.func @mbarrier_arrive_drop_shared(%arg0: !llvm.ptr<3>, %arg1: i32) {
    %0 = nvvm.mbarrier.arrive_drop %arg0 : !llvm.ptr<3> -> i64
    %1 = nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr<3> -> i64
    %2 = nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr<3> -> i64
    %3 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3> -> i64
    %4 = nvvm.mbarrier.arrive_drop %arg0 {relaxed = true} : !llvm.ptr<3> -> i64
    %5 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr<3> -> i64
    %6 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr<3> -> i64
    %7 = nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3> -> i64
    llvm.return
  }
  llvm.func @mbarrier_arrive_drop_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: i32) {
    nvvm.mbarrier.arrive_drop %arg0 : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0 {relaxed = true} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>
    nvvm.mbarrier.arrive_drop %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>
    llvm.return
  }
  llvm.func @mbarrier_arrive_drop_nocomplete(%arg0: !llvm.ptr) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    %1 = nvvm.mbarrier.arrive_drop.nocomplete %arg0, %0 : !llvm.ptr, i32 -> i64
    llvm.return
  }
  llvm.func @mbarrier_arrive_drop_nocomplete_shared(%arg0: !llvm.ptr<3>) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    %1 = nvvm.mbarrier.arrive_drop.nocomplete %arg0, %0 : !llvm.ptr<3>, i32 -> i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr, %arg7: i32):
    %12 = "nvvm.mbarrier.arrive_drop"(%arg6) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr) -> i64
    %13 = "nvvm.mbarrier.arrive_drop"(%arg6, %arg7) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %14 = "nvvm.mbarrier.arrive_drop"(%arg6, %arg7) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %15 = "nvvm.mbarrier.arrive_drop"(%arg6, %arg7) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    %16 = "nvvm.mbarrier.arrive_drop"(%arg6) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr) -> i64
    %17 = "nvvm.mbarrier.arrive_drop"(%arg6, %arg7) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %18 = "nvvm.mbarrier.arrive_drop"(%arg6, %arg7) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %19 = "nvvm.mbarrier.arrive_drop"(%arg6, %arg7) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<3>, %arg5: i32):
    %4 = "nvvm.mbarrier.arrive_drop"(%arg4) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>) -> i64
    %5 = "nvvm.mbarrier.arrive_drop"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %6 = "nvvm.mbarrier.arrive_drop"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %7 = "nvvm.mbarrier.arrive_drop"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i64
    %8 = "nvvm.mbarrier.arrive_drop"(%arg4) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>) -> i64
    %9 = "nvvm.mbarrier.arrive_drop"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %10 = "nvvm.mbarrier.arrive_drop"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %11 = "nvvm.mbarrier.arrive_drop"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<7>, %arg3: i32):
    "nvvm.mbarrier.arrive_drop"(%arg2) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg2) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_nocomplete", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr):
    %2 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    %3 = "nvvm.mbarrier.arrive_drop.nocomplete"(%arg1, %2) : (!llvm.ptr, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_nocomplete_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    %1 = "nvvm.mbarrier.arrive_drop.nocomplete"(%arg0, %0) : (!llvm.ptr<3>, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_5 {
            input: r#"llvm.func @llvm_nvvm_tcgen05_alloc(%addr : !llvm.ptr, %ncols : i32) {
  nvvm.tcgen05.alloc %addr, %ncols : !llvm.ptr, i32

  nvvm.tcgen05.alloc %addr, %ncols {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i32
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_alloc_shared(%addr : !llvm.ptr<3>, %ncols : i32) {
  nvvm.tcgen05.alloc %addr, %ncols : !llvm.ptr<3>, i32

  nvvm.tcgen05.alloc %addr, %ncols {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i32
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_dealloc(%addr : !llvm.ptr<6>, %ncols : i32) {
  nvvm.tcgen05.dealloc %addr, %ncols : !llvm.ptr<6>, i32

  nvvm.tcgen05.dealloc %addr, %ncols {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<6>, i32
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_relinquish_alloc_permit() {
  nvvm.tcgen05.relinquish_alloc_permit

  nvvm.tcgen05.relinquish_alloc_permit {group = #nvvm.cta_group<cta_2>}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_tcgen05_alloc(%arg0: !llvm.ptr, %arg1: i32) {
    nvvm.tcgen05.alloc %arg0, %arg1 : !llvm.ptr, i32
    nvvm.tcgen05.alloc %arg0, %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i32
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_alloc_shared(%arg0: !llvm.ptr<3>, %arg1: i32) {
    nvvm.tcgen05.alloc %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.tcgen05.alloc %arg0, %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i32
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_dealloc(%arg0: !llvm.ptr<6>, %arg1: i32) {
    nvvm.tcgen05.dealloc %arg0, %arg1 : !llvm.ptr<6>, i32
    nvvm.tcgen05.dealloc %arg0, %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<6>, i32
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_relinquish_alloc_permit() {
    nvvm.tcgen05.relinquish_alloc_permit
    nvvm.tcgen05.relinquish_alloc_permit {group = #nvvm.cta_group<cta_2>}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_alloc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr, %arg5: i32):
    "nvvm.tcgen05.alloc"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr, i32) -> ()
    "nvvm.tcgen05.alloc"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_alloc_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>, %arg3: i32):
    "nvvm.tcgen05.alloc"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.tcgen05.alloc"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_dealloc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i32):
    "nvvm.tcgen05.dealloc"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<6>, i32) -> ()
    "nvvm.tcgen05.dealloc"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<6>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_relinquish_alloc_permit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.tcgen05.relinquish_alloc_permit"() <{group = #nvvm.cta_group<cta_1>}> : () -> ()
    "nvvm.tcgen05.relinquish_alloc_permit"() <{group = #nvvm.cta_group<cta_2>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_6 {
            input: r#"llvm.func @nvvm_special_regs_clock() -> !llvm.struct<(i32, i32)> {
  %0 = llvm.mlir.zero: !llvm.struct<(i32, i32)>
  %1 = nvvm.read.ptx.sreg.clock : i32
  %2 = nvvm.read.ptx.sreg.clock : i32
  %4 = llvm.insertvalue %1, %0[0]: !llvm.struct<(i32, i32)>
  %5 = llvm.insertvalue %2, %4[1]: !llvm.struct<(i32, i32)>
  llvm.return %5: !llvm.struct<(i32, i32)>
}

llvm.func @nvvm_special_regs_clock64() -> !llvm.struct<(i64, i64)> {
  %0 = llvm.mlir.zero: !llvm.struct<(i64, i64)>
  %1 = nvvm.read.ptx.sreg.clock64 : i64
  %2 = nvvm.read.ptx.sreg.clock64 : i64
  %4 = llvm.insertvalue %1, %0[0]: !llvm.struct<(i64, i64)>
  %5 = llvm.insertvalue %2, %4[1]: !llvm.struct<(i64, i64)>
  llvm.return %5: !llvm.struct<(i64, i64)>
}

llvm.func @nvvm_special_regs_globaltimer() -> !llvm.struct<(i64, i64)> {
  %0 = llvm.mlir.zero: !llvm.struct<(i64, i64)>
  %1 = nvvm.read.ptx.sreg.globaltimer : i64
  %2 = nvvm.read.ptx.sreg.globaltimer : i64
  %4 = llvm.insertvalue %1, %0[0]: !llvm.struct<(i64, i64)>
  %5 = llvm.insertvalue %2, %4[1]: !llvm.struct<(i64, i64)>
  llvm.return %5: !llvm.struct<(i64, i64)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_special_regs_clock() -> !llvm.struct<(i32, i32)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i32, i32)>
    %1 = nvvm.read.ptx.sreg.clock : i32
    %2 = nvvm.read.ptx.sreg.clock : i32
    %3 = llvm.insertvalue %1, %0[0] : !llvm.struct<(i32, i32)> 
    %4 = llvm.insertvalue %2, %3[1] : !llvm.struct<(i32, i32)> 
    llvm.return %4 : !llvm.struct<(i32, i32)>
  }
  llvm.func @nvvm_special_regs_clock64() -> !llvm.struct<(i64, i64)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i64, i64)>
    %1 = nvvm.read.ptx.sreg.clock64 : i64
    %2 = nvvm.read.ptx.sreg.clock64 : i64
    %3 = llvm.insertvalue %1, %0[0] : !llvm.struct<(i64, i64)> 
    %4 = llvm.insertvalue %2, %3[1] : !llvm.struct<(i64, i64)> 
    llvm.return %4 : !llvm.struct<(i64, i64)>
  }
  llvm.func @nvvm_special_regs_globaltimer() -> !llvm.struct<(i64, i64)> {
    %0 = llvm.mlir.zero : !llvm.struct<(i64, i64)>
    %1 = nvvm.read.ptx.sreg.globaltimer : i64
    %2 = nvvm.read.ptx.sreg.globaltimer : i64
    %3 = llvm.insertvalue %1, %0[0] : !llvm.struct<(i64, i64)> 
    %4 = llvm.insertvalue %2, %3[1] : !llvm.struct<(i64, i64)> 
    llvm.return %4 : !llvm.struct<(i64, i64)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, i32)> ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_special_regs_clock", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %10 = "llvm.mlir.zero"() : () -> !llvm.struct<(i32, i32)>
    %11 = "nvvm.read.ptx.sreg.clock"() : () -> i32
    %12 = "nvvm.read.ptx.sreg.clock"() : () -> i32
    %13 = "llvm.insertvalue"(%10, %11) <{position = array<i64: 0>}> : (!llvm.struct<(i32, i32)>, i32) -> !llvm.struct<(i32, i32)>
    %14 = "llvm.insertvalue"(%13, %12) <{position = array<i64: 1>}> : (!llvm.struct<(i32, i32)>, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%14) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i64, i64)> ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_special_regs_clock64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %5 = "llvm.mlir.zero"() : () -> !llvm.struct<(i64, i64)>
    %6 = "nvvm.read.ptx.sreg.clock64"() : () -> i64
    %7 = "nvvm.read.ptx.sreg.clock64"() : () -> i64
    %8 = "llvm.insertvalue"(%5, %6) <{position = array<i64: 0>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    %9 = "llvm.insertvalue"(%8, %7) <{position = array<i64: 1>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    "llvm.return"(%9) : (!llvm.struct<(i64, i64)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i64, i64)> ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_special_regs_globaltimer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.zero"() : () -> !llvm.struct<(i64, i64)>
    %1 = "nvvm.read.ptx.sreg.globaltimer"() : () -> i64
    %2 = "nvvm.read.ptx.sreg.globaltimer"() : () -> i64
    %3 = "llvm.insertvalue"(%0, %1) <{position = array<i64: 0>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    %4 = "llvm.insertvalue"(%3, %2) <{position = array<i64: 1>}> : (!llvm.struct<(i64, i64)>, i64) -> !llvm.struct<(i64, i64)>
    "llvm.return"(%4) : (!llvm.struct<(i64, i64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_7 {
            input: r#"llvm.func @llvm_nvvm_cp_async_bulk_global_to_shared_cluster(%dst : !llvm.ptr<7>, %src : !llvm.ptr<1>, %mbar : !llvm.ptr<3>, %size : i32, %mc : i16, %ch : i64) {
  nvvm.cp.async.bulk.shared.cluster.global %dst, %src, %mbar, %size : !llvm.ptr<7>, !llvm.ptr<1>

  nvvm.cp.async.bulk.shared.cluster.global %dst, %src, %mbar, %size l2_cache_hint = %ch : !llvm.ptr<7>, !llvm.ptr<1>

  nvvm.cp.async.bulk.shared.cluster.global %dst, %src, %mbar, %size multicast_mask = %mc : !llvm.ptr<7>, !llvm.ptr<1>

  nvvm.cp.async.bulk.shared.cluster.global %dst, %src, %mbar, %size multicast_mask = %mc l2_cache_hint = %ch : !llvm.ptr<7>, !llvm.ptr<1>
  llvm.return
}

llvm.func @llvm_nvvm_cp_async_bulk_global_to_shared_cta(%dst : !llvm.ptr<3>, %src : !llvm.ptr<1>, %mbar : !llvm.ptr<3>, %size : i32, %ch : i64) {
  nvvm.cp.async.bulk.shared.cluster.global %dst, %src, %mbar, %size : !llvm.ptr<3>, !llvm.ptr<1>

  nvvm.cp.async.bulk.shared.cluster.global %dst, %src, %mbar, %size l2_cache_hint = %ch : !llvm.ptr<3>, !llvm.ptr<1>

  llvm.return
}

llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_shared_cluster(%dst : !llvm.ptr<7>, %src : !llvm.ptr<3>, %mbar : !llvm.ptr<3>, %size : i32) {
  nvvm.cp.async.bulk.shared.cluster.shared.cta %dst, %src, %mbar, %size : !llvm.ptr<7>, !llvm.ptr<3>
  llvm.return
}

llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_global(%dst : !llvm.ptr<1>, %src : !llvm.ptr<3>, %size : i32, %ch : i64) {
  nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size : !llvm.ptr<1>, !llvm.ptr<3>

  nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size l2_cache_hint = %ch : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}

llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_global_bytemask(%dst : !llvm.ptr<1>, %src : !llvm.ptr<3>, %size : i32, %ch : i64, %mask : i16) {
  nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size byte_mask = %mask : !llvm.ptr<1>, !llvm.ptr<3>

  nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size l2_cache_hint = %ch byte_mask = %mask : !llvm.ptr<1>, !llvm.ptr<3>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_cp_async_bulk_global_to_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: !llvm.ptr<1>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i16, %arg5: i64) {
    nvvm.cp.async.bulk.shared.cluster.global %arg0, %arg1, %arg2, %arg3 : !llvm.ptr<7>, <1>
    nvvm.cp.async.bulk.shared.cluster.global %arg0, %arg1, %arg2, %arg3 l2_cache_hint = %arg5 : !llvm.ptr<7>, <1>
    nvvm.cp.async.bulk.shared.cluster.global %arg0, %arg1, %arg2, %arg3 multicast_mask = %arg4 : !llvm.ptr<7>, <1>
    nvvm.cp.async.bulk.shared.cluster.global %arg0, %arg1, %arg2, %arg3 multicast_mask = %arg4 l2_cache_hint = %arg5 : !llvm.ptr<7>, <1>
    llvm.return
  }
  llvm.func @llvm_nvvm_cp_async_bulk_global_to_shared_cta(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i64) {
    nvvm.cp.async.bulk.shared.cluster.global %arg0, %arg1, %arg2, %arg3 : !llvm.ptr<3>, <1>
    nvvm.cp.async.bulk.shared.cluster.global %arg0, %arg1, %arg2, %arg3 l2_cache_hint = %arg4 : !llvm.ptr<3>, <1>
    llvm.return
  }
  llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: !llvm.ptr<3>, %arg2: !llvm.ptr<3>, %arg3: i32) {
    nvvm.cp.async.bulk.shared.cluster.shared.cta %arg0, %arg1, %arg2, %arg3 : <7>, <3>
    llvm.return
  }
  llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_global(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i64) {
    nvvm.cp.async.bulk.global.shared.cta %arg0, %arg1, %arg2 : <1>, <3>
    nvvm.cp.async.bulk.global.shared.cta %arg0, %arg1, %arg2 l2_cache_hint = %arg3 : <1>, <3>
    llvm.return
  }
  llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_global_bytemask(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i64, %arg4: i16) {
    nvvm.cp.async.bulk.global.shared.cta %arg0, %arg1, %arg2 byte_mask = %arg4 : <1>, <3>
    nvvm.cp.async.bulk.global.shared.cta %arg0, %arg1, %arg2 l2_cache_hint = %arg3 byte_mask = %arg4 : <1>, <3>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, ptr<1>, ptr<3>, i32, i16, i64)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_cp_async_bulk_global_to_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg18: !llvm.ptr<7>, %arg19: !llvm.ptr<1>, %arg20: !llvm.ptr<3>, %arg21: i32, %arg22: i16, %arg23: i64):
    "nvvm.cp.async.bulk.shared.cluster.global"(%arg18, %arg19, %arg20, %arg21) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0>}> : (!llvm.ptr<7>, !llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "nvvm.cp.async.bulk.shared.cluster.global"(%arg18, %arg19, %arg20, %arg21, %arg23) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr<1>, !llvm.ptr<3>, i32, i64) -> ()
    "nvvm.cp.async.bulk.shared.cluster.global"(%arg18, %arg19, %arg20, %arg21, %arg22) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<7>, !llvm.ptr<1>, !llvm.ptr<3>, i32, i16) -> ()
    "nvvm.cp.async.bulk.shared.cluster.global"(%arg18, %arg19, %arg20, %arg21, %arg22, %arg23) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1>}> : (!llvm.ptr<7>, !llvm.ptr<1>, !llvm.ptr<3>, i32, i16, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr<1>, ptr<3>, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_cp_async_bulk_global_to_shared_cta", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg13: !llvm.ptr<3>, %arg14: !llvm.ptr<1>, %arg15: !llvm.ptr<3>, %arg16: i32, %arg17: i64):
    "nvvm.cp.async.bulk.shared.cluster.global"(%arg13, %arg14, %arg15, %arg16) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0>}> : (!llvm.ptr<3>, !llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "nvvm.cp.async.bulk.shared.cluster.global"(%arg13, %arg14, %arg15, %arg16, %arg17) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1>}> : (!llvm.ptr<3>, !llvm.ptr<1>, !llvm.ptr<3>, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, ptr<3>, ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_cp_async_bulk_shared_cta_to_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: !llvm.ptr<7>, %arg10: !llvm.ptr<3>, %arg11: !llvm.ptr<3>, %arg12: i32):
    "nvvm.cp.async.bulk.shared.cluster.shared.cta"(%arg9, %arg10, %arg11, %arg12) : (!llvm.ptr<7>, !llvm.ptr<3>, !llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_cp_async_bulk_shared_cta_to_global", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: !llvm.ptr<1>, %arg6: !llvm.ptr<3>, %arg7: i32, %arg8: i64):
    "nvvm.cp.async.bulk.global.shared.cta"(%arg5, %arg6, %arg7) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "nvvm.cp.async.bulk.global.shared.cta"(%arg5, %arg6, %arg7, %arg8) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>, i32, i64, i16)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_cp_async_bulk_shared_cta_to_global_bytemask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i64, %arg4: i16):
    "nvvm.cp.async.bulk.global.shared.cta"(%arg0, %arg1, %arg2, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 1>}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32, i16) -> ()
    "nvvm.cp.async.bulk.global.shared.cta"(%arg0, %arg1, %arg2, %arg3, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32, i64, i16) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_8 {
            input: r#"llvm.func @mbarrier_arrive_drop_expect_tx_generic(%barrier: !llvm.ptr, %txcount : i32) {
  %0 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount : !llvm.ptr, i32 -> i64
  %1 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>} : !llvm.ptr, i32 -> i64
  %2 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i64

  %3 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {relaxed = true} : !llvm.ptr, i32 -> i64
  %4 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr, i32 -> i64
  %5 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr, i32 -> i64
  llvm.return
}

llvm.func @mbarrier_arrive_drop_expect_tx_shared(%barrier: !llvm.ptr<3>, %txcount : i32) {
  %0 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount : !llvm.ptr<3>, i32 -> i64
  %1 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<3>, i32 -> i64
  %2 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i64

  %3 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {relaxed = true} : !llvm.ptr<3>, i32 -> i64
  %4 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr<3>, i32 -> i64
  %5 = nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr<3>, i32 -> i64
  llvm.return
}

llvm.func @mbarrier_arrive_drop_expect_tx_shared_cluster(%barrier: !llvm.ptr<7>, %txcount : i32) {
  nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32

  nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {relaxed = true} : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cta>, relaxed = true} : !llvm.ptr<7>, i32
  nvvm.mbarrier.arrive_drop.expect_tx %barrier, %txcount {scope = #nvvm.mem_scope<cluster>, relaxed = true} : !llvm.ptr<7>, i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_arrive_drop_expect_tx_generic(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 : !llvm.ptr, i32 -> i64
    %1 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 : !llvm.ptr, i32 -> i64
    %2 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i64
    %3 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr, i32 -> i64
    %4 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr, i32 -> i64
    %5 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i64
    llvm.return
  }
  llvm.func @mbarrier_arrive_drop_expect_tx_shared(%arg0: !llvm.ptr<3>, %arg1: i32) {
    %0 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 : !llvm.ptr<3>, i32 -> i64
    %1 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 : !llvm.ptr<3>, i32 -> i64
    %2 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i64
    %3 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr<3>, i32 -> i64
    %4 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr<3>, i32 -> i64
    %5 = nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i64
    llvm.return
  }
  llvm.func @mbarrier_arrive_drop_expect_tx_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: i32) {
    nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true} : !llvm.ptr<7>, i32
    nvvm.mbarrier.arrive_drop.expect_tx %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_expect_tx_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr, %arg5: i32):
    %6 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %7 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %8 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    %9 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %10 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i64
    %11 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_expect_tx_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>, %arg3: i32):
    %0 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %1 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %2 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i64
    %3 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %4 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i64
    %5 = "nvvm.mbarrier.arrive_drop.expect_tx"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_arrive_drop_expect_tx_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<7>, %arg1: i32):
    "nvvm.mbarrier.arrive_drop.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop.expect_tx"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.arrive_drop.expect_tx"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_9 {
            input: r#"llvm.func @convert_f32x2_to_s2f6x2(%srcA : f32, %srcB : f32) -> i16 {
  %res1 = nvvm.convert.f32x2.to.s2f6x2 %srcA, %srcB : i16
  %res2 = nvvm.convert.f32x2.to.s2f6x2 %srcA, %srcB {relu = true} : i16

  // Combine results to avoid dead code elimination
  %final_result = llvm.or %res1, %res2 : i16
  llvm.return %final_result : i16
}

llvm.func @convert_f32x2_to_s2f6x2_scale(%srcA : f32, %srcB : f32, %scale : i16) -> i16 {
  %res1 = nvvm.convert.f32x2.to.s2f6x2 %srcA, %srcB, %scale : i16
  %res2 = nvvm.convert.f32x2.to.s2f6x2 %srcA, %srcB, %scale {relu = true} : i16

  // Combine results to avoid dead code elimination
  %final_result = llvm.or %res1, %res2 : i16
  llvm.return %final_result : i16
}

llvm.func @convert_f32x2_to_s2f6x2_vector(%srcA : f32, %srcB : f32) -> vector<2xi8> {
  %res1 = nvvm.convert.f32x2.to.s2f6x2 %srcA, %srcB : vector<2xi8>
  llvm.return %res1 : vector<2xi8>
}

llvm.func @convert_f32x2_to_s2f6x2_vector_scale(%srcA : f32, %srcB : f32, %scale : i16) -> vector<2xi8> {
  %res1 = nvvm.convert.f32x2.to.s2f6x2 %srcA, %srcB, %scale : vector<2xi8>
  llvm.return %res1 : vector<2xi8>
}

llvm.func @convert_bf16x2_to_s2f6x2(%srcA : vector<2xbf16>) -> i16 {
  %res1 = nvvm.convert.bf16x2.to.s2f6x2 %srcA : vector<2xbf16> -> i16
  %res2 = nvvm.convert.bf16x2.to.s2f6x2 %srcA {relu = true} : vector<2xbf16> -> i16

  // Combine results to avoid dead code elimination
  %final_result = llvm.or %res1, %res2 : i16
  llvm.return %final_result : i16
}

llvm.func @convert_bf16x2_to_s2f6x2_scale(%srcA : vector<2xbf16>, %scale : i16) -> i16 {
  %res1 = nvvm.convert.bf16x2.to.s2f6x2 %srcA, %scale : vector<2xbf16> -> i16
  %res2 = nvvm.convert.bf16x2.to.s2f6x2 %srcA, %scale {relu = true} : vector<2xbf16> -> i16

  // Combine results to avoid dead code elimination
  %final_result = llvm.or %res1, %res2 : i16
  llvm.return %final_result : i16
}

llvm.func @convert_bf16x2_to_s2f6x2_vector(%srcA : vector<2xbf16>) -> vector<2xi8> {
  %res1 = nvvm.convert.bf16x2.to.s2f6x2 %srcA : vector<2xbf16> -> vector<2xi8>
  llvm.return %res1 : vector<2xi8>
}

llvm.func @convert_bf16x2_to_s2f6x2_vector_scale(%srcA : vector<2xbf16>, %scale : i16) -> vector<2xi8> {
  %res1 = nvvm.convert.bf16x2.to.s2f6x2 %srcA, %scale : vector<2xbf16> -> vector<2xi8>
  llvm.return %res1 : vector<2xi8>
}

// 1. no relu, no scale, no satfinite
llvm.func @convert_s2f6x2_to_bf16x2(%src : vector<2xi8>) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 2. relu, no scale, no satfinite
llvm.func @convert_s2f6x2_to_bf16x2_relu(%src : vector<2xi8>) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src {relu = true} : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 3. no relu, with scale, no satfinite
llvm.func @convert_s2f6x2_to_bf16x2_scale(%src : vector<2xi8>, %scale : i16) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src, %scale : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 4. relu, with scale, no satfinite
llvm.func @convert_s2f6x2_to_bf16x2_scale_relu(%src : vector<2xi8>, %scale : i16) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src, %scale {relu = true} : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 5. no relu, no scale, satfinite
llvm.func @convert_s2f6x2_to_bf16x2_satfinite(%src : vector<2xi8>) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 6. relu, no scale, satfinite
llvm.func @convert_s2f6x2_to_bf16x2_relu_satfinite(%src : vector<2xi8>) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 7. no relu, with scale, satfinite
llvm.func @convert_s2f6x2_to_bf16x2_scale_satfinite(%src : vector<2xi8>, %scale : i16) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src, %scale {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}

// 8. relu, with scale, satfinite
llvm.func @convert_s2f6x2_to_bf16x2_scale_relu_satfinite(%src : vector<2xi8>, %scale : i16) -> vector<2xbf16> {
  %res = nvvm.convert.s2f6x2.to.bf16x2 %src, %scale {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
  llvm.return %res : vector<2xbf16>
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x2_to_s2f6x2(%arg0: f32, %arg1: f32) -> i16 {
    %0 = nvvm.convert.f32x2.to.s2f6x2 %arg0, %arg1 : i16
    %1 = nvvm.convert.f32x2.to.s2f6x2 %arg0, %arg1 {relu = true} : i16
    %2 = llvm.or %0, %1 : i16
    llvm.return %2 : i16
  }
  llvm.func @convert_f32x2_to_s2f6x2_scale(%arg0: f32, %arg1: f32, %arg2: i16) -> i16 {
    %0 = nvvm.convert.f32x2.to.s2f6x2 %arg0, %arg1, %arg2 : i16
    %1 = nvvm.convert.f32x2.to.s2f6x2 %arg0, %arg1, %arg2 {relu = true} : i16
    %2 = llvm.or %0, %1 : i16
    llvm.return %2 : i16
  }
  llvm.func @convert_f32x2_to_s2f6x2_vector(%arg0: f32, %arg1: f32) -> vector<2xi8> {
    %0 = nvvm.convert.f32x2.to.s2f6x2 %arg0, %arg1 : vector<2xi8>
    llvm.return %0 : vector<2xi8>
  }
  llvm.func @convert_f32x2_to_s2f6x2_vector_scale(%arg0: f32, %arg1: f32, %arg2: i16) -> vector<2xi8> {
    %0 = nvvm.convert.f32x2.to.s2f6x2 %arg0, %arg1, %arg2 : vector<2xi8>
    llvm.return %0 : vector<2xi8>
  }
  llvm.func @convert_bf16x2_to_s2f6x2(%arg0: vector<2xbf16>) -> i16 {
    %0 = nvvm.convert.bf16x2.to.s2f6x2 %arg0 : vector<2xbf16> -> i16
    %1 = nvvm.convert.bf16x2.to.s2f6x2 %arg0 {relu = true} : vector<2xbf16> -> i16
    %2 = llvm.or %0, %1 : i16
    llvm.return %2 : i16
  }
  llvm.func @convert_bf16x2_to_s2f6x2_scale(%arg0: vector<2xbf16>, %arg1: i16) -> i16 {
    %0 = nvvm.convert.bf16x2.to.s2f6x2 %arg0, %arg1 : vector<2xbf16> -> i16
    %1 = nvvm.convert.bf16x2.to.s2f6x2 %arg0, %arg1 {relu = true} : vector<2xbf16> -> i16
    %2 = llvm.or %0, %1 : i16
    llvm.return %2 : i16
  }
  llvm.func @convert_bf16x2_to_s2f6x2_vector(%arg0: vector<2xbf16>) -> vector<2xi8> {
    %0 = nvvm.convert.bf16x2.to.s2f6x2 %arg0 : vector<2xbf16> -> vector<2xi8>
    llvm.return %0 : vector<2xi8>
  }
  llvm.func @convert_bf16x2_to_s2f6x2_vector_scale(%arg0: vector<2xbf16>, %arg1: i16) -> vector<2xi8> {
    %0 = nvvm.convert.bf16x2.to.s2f6x2 %arg0, %arg1 : vector<2xbf16> -> vector<2xi8>
    llvm.return %0 : vector<2xi8>
  }
  llvm.func @convert_s2f6x2_to_bf16x2(%arg0: vector<2xi8>) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0 : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
  llvm.func @convert_s2f6x2_to_bf16x2_relu(%arg0: vector<2xi8>) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0 {relu = true} : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
  llvm.func @convert_s2f6x2_to_bf16x2_scale(%arg0: vector<2xi8>, %arg1: i16) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0, %arg1 : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
  llvm.func @convert_s2f6x2_to_bf16x2_scale_relu(%arg0: vector<2xi8>, %arg1: i16) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0, %arg1 {relu = true} : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
  llvm.func @convert_s2f6x2_to_bf16x2_satfinite(%arg0: vector<2xi8>) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
  llvm.func @convert_s2f6x2_to_bf16x2_relu_satfinite(%arg0: vector<2xi8>) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
  llvm.func @convert_s2f6x2_to_bf16x2_scale_satfinite(%arg0: vector<2xi8>, %arg1: i16) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0, %arg1 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
  llvm.func @convert_s2f6x2_to_bf16x2_scale_relu_satfinite(%arg0: vector<2xi8>, %arg1: i16) -> vector<2xbf16> {
    %0 = nvvm.convert.s2f6x2.to.bf16x2 %arg0, %arg1 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> -> vector<2xbf16>
    llvm.return %0 : vector<2xbf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i16 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_s2f6x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg26: f32, %arg27: f32):
    %21 = "nvvm.convert.f32x2.to.s2f6x2"(%arg26, %arg27) <{relu = false}> : (f32, f32) -> i16
    %22 = "nvvm.convert.f32x2.to.s2f6x2"(%arg26, %arg27) <{relu = true}> : (f32, f32) -> i16
    %23 = "llvm.or"(%21, %22) : (i16, i16) -> i16
    "llvm.return"(%23) : (i16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i16 (f32, f32, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_s2f6x2_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg23: f32, %arg24: f32, %arg25: i16):
    %18 = "nvvm.convert.f32x2.to.s2f6x2"(%arg23, %arg24, %arg25) <{relu = false}> : (f32, f32, i16) -> i16
    %19 = "nvvm.convert.f32x2.to.s2f6x2"(%arg23, %arg24, %arg25) <{relu = true}> : (f32, f32, i16) -> i16
    %20 = "llvm.or"(%18, %19) : (i16, i16) -> i16
    "llvm.return"(%20) : (i16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi8> (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_s2f6x2_vector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg21: f32, %arg22: f32):
    %17 = "nvvm.convert.f32x2.to.s2f6x2"(%arg21, %arg22) <{relu = false}> : (f32, f32) -> vector<2xi8>
    "llvm.return"(%17) : (vector<2xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi8> (f32, f32, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_s2f6x2_vector_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg18: f32, %arg19: f32, %arg20: i16):
    %16 = "nvvm.convert.f32x2.to.s2f6x2"(%arg18, %arg19, %arg20) <{relu = false}> : (f32, f32, i16) -> vector<2xi8>
    "llvm.return"(%16) : (vector<2xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i16 (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_s2f6x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg17: vector<2xbf16>):
    %13 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg17) <{relu = false}> : (vector<2xbf16>) -> i16
    %14 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg17) <{relu = true}> : (vector<2xbf16>) -> i16
    %15 = "llvm.or"(%13, %14) : (i16, i16) -> i16
    "llvm.return"(%15) : (i16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i16 (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_s2f6x2_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg15: vector<2xbf16>, %arg16: i16):
    %10 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg15, %arg16) <{relu = false}> : (vector<2xbf16>, i16) -> i16
    %11 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg15, %arg16) <{relu = true}> : (vector<2xbf16>, i16) -> i16
    %12 = "llvm.or"(%10, %11) : (i16, i16) -> i16
    "llvm.return"(%12) : (i16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi8> (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_s2f6x2_vector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: vector<2xbf16>):
    %9 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg14) <{relu = false}> : (vector<2xbf16>) -> vector<2xi8>
    "llvm.return"(%9) : (vector<2xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi8> (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_s2f6x2_vector_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: vector<2xbf16>, %arg13: i16):
    %8 = "nvvm.convert.bf16x2.to.s2f6x2"(%arg12, %arg13) <{relu = false}> : (vector<2xbf16>, i16) -> vector<2xi8>
    "llvm.return"(%8) : (vector<2xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg11: vector<2xi8>):
    %7 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg11) <{relu = false, sat = #nvvm.sat_mode<none>}> : (vector<2xi8>) -> vector<2xbf16>
    "llvm.return"(%7) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: vector<2xi8>):
    %6 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg10) <{relu = true, sat = #nvvm.sat_mode<none>}> : (vector<2xi8>) -> vector<2xbf16>
    "llvm.return"(%6) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: vector<2xi8>, %arg9: i16):
    %5 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg8, %arg9) <{relu = false, sat = #nvvm.sat_mode<none>}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"(%5) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_scale_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: vector<2xi8>, %arg7: i16):
    %4 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg6, %arg7) <{relu = true, sat = #nvvm.sat_mode<none>}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"(%4) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_satfinite", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: vector<2xi8>):
    %3 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg5) <{relu = false, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xi8>) -> vector<2xbf16>
    "llvm.return"(%3) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_relu_satfinite", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: vector<2xi8>):
    %2 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg4) <{relu = true, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xi8>) -> vector<2xbf16>
    "llvm.return"(%2) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_scale_satfinite", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xi8>, %arg3: i16):
    %1 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg2, %arg3) <{relu = false, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"(%1) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xbf16> (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_s2f6x2_to_bf16x2_scale_relu_satfinite", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>, %arg1: i16):
    %0 = "nvvm.convert.s2f6x2.to.bf16x2"(%arg0, %arg1) <{relu = true, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"(%0) : (vector<2xbf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_10 {
            input: r#"llvm.func @nvvm_tcgen05_mma_ws_sp(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_ws_sp_zero_col_mask(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %spmetadata: !llvm.ptr<6>, %zero_col_mask: i64) {

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.ws.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_ws_sp(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i32, %arg4: i1, %arg5: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_ws_sp_zero_col_mask(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i32, %arg4: i1, %arg5: !llvm.ptr<6>, %arg6: i64) {
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.ws.sp %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i32, i1, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_ws_sp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: !llvm.ptr<6>, %arg8: i64, %arg9: i64, %arg10: i32, %arg11: i1, %arg12: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i32, i1, ptr<6>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_ws_sp_zero_col_mask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i32, %arg4: i1, %arg5: !llvm.ptr<6>, %arg6: i64):
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.ws.sp"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_11 {
            input: r#"// This program performs 128x128x128 GEMM (F32 += F16 * F16)
//
// ## Sequential
// for(128)
//  for(128)
//   for(128)
//    D += A * B
//
// ## Parallel 1 CTA with 1 Warpgroup with 2 pipelining stage
//
//  cuda kernel() {
//    mbarriers.init[2]
//    for(i = 0;...2) {
//       tma.load shmem_buffer<i x...>
//       mbarrier.expect_tx group[i]
//    }
//    result = 
//      for(i = 0;...2) {
//        pipe = i % 2
//        mbarrier.wait [pipe]
//        lhs = shmem_buffer_lhs<pipe x 128 x 64>
//        rhs = shmem_buffer_rhs<pipe x 64 x 128>
//        yield nvgpu.warpgroup.mma (lhs, rhs)
//        ---------------------------------------------------------------------
//        Expanded : nvgpu.warpgroup.mma [128][128]+=[128][64]*[64][128]
//                       wgmma.m64n128k16(A[0:64][0:16]  *  B[0:16][0:128])
//                       wgmma.m64n128k16(A[0:64][16:32] *  B[16:32][0:128])
//                       wgmma.m64n128k16(A[0:64][32:48] *  B[32:48][0:128])
//                       wgmma.m64n128k16(A[0:64][48:64] *  B[48:64][0:128])
//                       wgmma.m64n128k16(A[64:128][0:16]  *  B[0:16][0:128])
//                       wgmma.m64n128k16(A[64:128][16:32] *  B[16:32][0:128])
//                       wgmma.m64n128k16(A[64:128][32:48] *  B[32:48][0:128])
//                       wgmma.m64n128k16(A[64:128][48:64] *  B[48:64][0:128])
//        ---------------------------------------------------------------------
//      }
//    nvgpu.store result -> shmem_buffer_result


!barrierType = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
!lhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>
!rhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>

func.func private @printMemrefF32(memref<*xf32>)

memref.global "private" @accShmem : memref<0xf32, 3> {alignment = 16 : i64}

func.func @main() {
  // matrix A (128*64) * matrix B (64*128) * stages(2)
  // matrix A [128][64] * matrix B[64][128] * stages(2)
  %shmemSize = arith.constant 65536 : i32
  %hc1 = arith.constant 1 : index
  %hc4096 = arith.constant 4096 : index
  %hc0 = arith.constant 0 : index
  %hc64 = arith.constant 64 : index
  %hc16 = arith.constant 16 : index
  %hc8 = arith.constant 8 : index
  %hc128 = arith.constant 128 : index
  %hc32 = arith.constant 32 : index
  %hc256 = arith.constant 256 : index
  %f0 = arith.constant 0.0 : f32

  // Step 1. Allocate and Initilize LHS and RHS Matrices 
  %matrixAHost = memref.alloc() : memref<128x128xf16>
  %matrixBHost = memref.alloc() : memref<128x128xf16>
  %matrixDHost = memref.alloc() : memref<128x128xf32>
  %matrixRefHost = memref.alloc() : memref<128x128xf32>
  scf.for %i = %hc0 to %hc128 step %hc1 {
    scf.for %j = %hc0 to %hc128 step %hc1 {
      %v0 = arith.muli %i, %hc128 : index         // i * 128
      %v00 = arith.addi %v0, %j : index           // i * 128 + j
      %v01 = arith.divui %v00, %hc8 : index        // (i * 128 + j) / 8
      %v02 = arith.remui %v01, %hc16 : index      // <<<<< mod 128
      %v2 = arith.index_cast %v02 : index to i32
      %vR = arith.sitofp %v2 : i32 to f16
      memref.store %vR, %matrixBHost[%i, %j] : memref<128x128xf16>
      %b0 = arith.muli %j, %hc64 : index
      %b00 = arith.addi %b0, %i : index
      %b01 = arith.divui %b00, %hc8 : index
      %b02 = arith.remui %b01, %hc16 : index      // <<<<< mod 128
      %v1 = arith.index_cast %b02 : index to i32
      %vL = arith.sitofp %v1 : i32 to f16
      memref.store %vL, %matrixAHost[%j, %i] : memref<128x128xf16>
      memref.store %f0, %matrixDHost[%i, %j] : memref<128x128xf32>
      memref.store %f0, %matrixRefHost[%i, %j] : memref<128x128xf32>
    }
  }

  // Step 2. Allocate Device Memory for LHS and RHS Matrices and Copy H2D
  %token = gpu.wait async
  %matrixA:2 = gpu.alloc async [%token] () : memref<128x128xf16>
  %matrixB:2 = gpu.alloc async [%token]  () : memref<128x128xf16>
  %matrixD:2 = gpu.alloc async [%token] () : memref<128x128xf32>
  %1 = gpu.memcpy async [%token] %matrixA, %matrixAHost : memref<128x128xf16>, memref<128x128xf16>
  %2 = gpu.memcpy async [%token] %matrixB, %matrixBHost : memref<128x128xf16>, memref<128x128xf16>
  %castA = memref.cast %matrixA : memref<128x128xf16> to memref<*xf16>
  %castB = memref.cast %matrixB : memref<128x128xf16> to memref<*xf16>

  // Step 3. Create TMA Descriptor
  %descA = nvgpu.tma.create.descriptor %castA box[%hc128, %hc64] : memref<*xf16> -> !lhsTensorMap
  %descB = nvgpu.tma.create.descriptor %castB box[%hc64, %hc64] : memref<*xf16> -> !rhsTensorMap

  // Step 4. Launch GPU Kernel
  gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %hc1, %arg7 = %hc1, %arg8 = %hc1) 
            threads(%arg3, %arg4, %arg5) in (%arg9 = %hc128, %arg10 = %hc1, %arg11 = %hc1) 
            dynamic_shared_memory_size %shmemSize 
  {  
    %align_matrixD = memref.assume_alignment %matrixD, 16 : memref<128x128xf32>

    %c256 = arith.constant 256 : index
    %c10000000 = arith.constant 10000000 : index
    %c32768 = arith.constant 32768 : index
    %c320 = arith.constant 320 : index
    %c192 = arith.constant 192 : index
    %c6 = arith.constant 6 : index
    %c5 = arith.constant 5 : index
    %c4 = arith.constant 4 : index
    %c3 = arith.constant 3 : index
    %c7 = arith.constant 7 : index    
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c32 = arith.constant 32 : index
    %c16 = arith.constant 16 : index
    %c4096 = arith.constant 4096 : index
    %c8 = arith.constant 8 : index
    %txcount = arith.constant 32768 : index     
    %c24576 = arith.constant 24576 : index
    %c16384 = arith.constant 16384 : index
    %c49152 = arith.constant 49152 : index
    %c57344 = arith.constant 57344 : index
    %c40960 = arith.constant 40960 : index

    %tidx = gpu.thread_id x
    %dynsmem = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
    %lhsShmem = memref.view %dynsmem[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<2x128x64xf16, #gpu.address_space<workgroup>>
    %rhsShmem = memref.view %dynsmem[%c32768][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<2x64x128xf16, #gpu.address_space<workgroup>> 

    // Step 1. [GPU] Create Async Transactional Barriers (mbarriers)
    %barrier = nvgpu.mbarrier.create -> !barrierType
    
    // Step 2. [GPU] Elect fastest thread in CTA
    %mask = arith.constant -1 : i32
    %i0 = arith.constant 0 : i32
    %i32 = arith.constant 32 : i32
    %i4 = arith.constant 4 : i32
    %lanePredicate = nvvm.elect.sync -> i1
    %warpIdx = arith.divui %tidx, %c32 : index
    %warpIdxi32 = index.casts %warpIdx : index to i32    
    %canonical_warp_idx = nvvm.shfl.sync idx %i32, %warpIdxi32, %i0, %mask : i32 -> i32
    %warp_idx_in_group = arith.remui %canonical_warp_idx, %i4 : i32
    %cnd1 = arith.cmpi eq, %warp_idx_in_group, %i0 : i32
    %cnd = arith.andi %cnd1, %lanePredicate : i1

    // Step 3. [GPU] Initialize mbarriers (predicated threadIdx==0)
    nvgpu.mbarrier.init %barrier[%c0], %c1, predicate = %cnd : !barrierType
    nvgpu.mbarrier.init %barrier[%c1], %c1, predicate = %cnd : !barrierType
    
    // Step 4.1 [GPU] Prefetch TMA Descriptors to L1 Cache (predicated)
    nvgpu.tma.prefetch.descriptor %descA, predicate = %cnd : !lhsTensorMap
    nvgpu.tma.prefetch.descriptor %descB, predicate = %cnd : !rhsTensorMap

    // Step 4.2 [GPU] TMA Load Pipeline 1 (predicated)
    %pipe1 = arith.constant 0 : index
    %lhsSlice1 = memref.view %dynsmem[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
    %halfFirst1 = memref.view %dynsmem[%c32768][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
    %halfSecond1 = memref.view %dynsmem[%c40960][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
    nvgpu.mbarrier.arrive.expect_tx %barrier[%pipe1], %txcount, predicate = %cnd : !barrierType        
    %dim1 = arith.muli %pipe1, %c64 : index
    nvgpu.tma.async.load %descA[%dim1, %c0], %barrier[%pipe1] to %lhsSlice1, predicate = %cnd : !lhsTensorMap, !barrierType -> memref<128x64xf16, #gpu.address_space<workgroup>>
    nvgpu.tma.async.load %descB[%c0, %dim1], %barrier[%pipe1] to %halfFirst1, predicate = %cnd : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
    nvgpu.tma.async.load %descB[%c64, %dim1], %barrier[%pipe1] to %halfSecond1, predicate = %cnd : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>

    // Step 5. [GPU] TMA Load Pipeline 2 (predicated)
    %pipe2 = arith.constant 1 : index
    %lhsSlice2 = memref.view %dynsmem[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
    %halfFirst2 = memref.view %dynsmem[%c49152][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
    %halfSecond2 = memref.view %dynsmem[%c57344][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
    nvgpu.mbarrier.arrive.expect_tx %barrier[%pipe2], %txcount, predicate = %cnd : !barrierType
    %dim2 = arith.muli %pipe2, %c64 : index  
    nvgpu.tma.async.load %descA[%dim2, %c0], %barrier[%pipe2] to %lhsSlice2, predicate = %cnd : !lhsTensorMap, !barrierType ->  memref<128x64xf16, #gpu.address_space<workgroup>>
    nvgpu.tma.async.load %descB[%c0, %dim2], %barrier[%pipe2] to %halfFirst2, predicate = %cnd : !rhsTensorMap, !barrierType ->  memref<64x64xf16, #gpu.address_space<workgroup>>
    nvgpu.tma.async.load %descB[%c64, %dim2], %barrier[%pipe2] to %halfSecond2, predicate = %cnd : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
    // Step 6. [GPU] Initiliaze accumulator matrix
    %14 = nvgpu.warpgroup.mma.init.accumulator -> <fragmented = vector<128x128xf32>>

    // Step 7. [GPU] Main Loop Starts
    %15 = scf.for %i = %c0 to %c2 step %c1 iter_args(%mc = %14) 
                    -> (!nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>)
    {
      %ticks = arith.constant 10000000 : index
      // TMA wait
      %phase_c0 = arith.constant 0 : i1
      nvgpu.mbarrier.try_wait.parity %barrier[%i], %phase_c0, %ticks : !barrierType
      %lhsSlice = memref.subview %lhsShmem [%i, 0, 0][1, 128, 64][1, 1, 1] : memref<2x128x64xf16, #gpu.address_space<workgroup>> to memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
      %rhsSlice = memref.subview %rhsShmem [%i, 0, 0][1, 64, 128][1, 1, 1] : memref<2x64x128xf16, #gpu.address_space<workgroup>> to memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>
      // Descriptor WGMMA
      %dA = nvgpu.warpgroup.generate.descriptor %lhsSlice, %descA : memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>, !lhsTensorMap -> !nvgpu.warpgroup.descriptor<tensor=memref<128x64xf16, 3>>
      %dB = nvgpu.warpgroup.generate.descriptor %rhsSlice, %descB : memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>, !rhsTensorMap -> !nvgpu.warpgroup.descriptor<tensor=memref<64x128xf16, 3>>
      // Perform WGMMA 128x128x64
      %md  = nvgpu.warpgroup.mma %dA, %dB, %mc {transposeB} : <tensor = memref<128x64xf16,3>>, <tensor = memref<64x128xf16,3>>, <fragmented = vector<128x128xf32>> -> <fragmented = vector<128x128xf32>>
      scf.yield %md : !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
    }
    
    // Step 8. Wait all to finish mma
    nvvm.wgmma.wait.group.sync.aligned 0

    // Step 9. [GPU] Epilogue, store fragmented register to shared memory
    %accShmem = memref.get_global @accShmem : memref<0xf32, 3>
    %accShmemPtr = memref.reinterpret_cast %accShmem to offset: [0], sizes: [128, 128], strides: [128, 1] : memref<0xf32, 3> to memref<128x128xf32, 3>
    nvgpu.warpgroup.mma.store %15, %accShmemPtr : <fragmented = vector<128x128xf32>> to memref<128x128xf32, 3>
    
    // Step 10. [GPU] Epilogue, shared memory to global memory
    %17 = arith.divui %tidx, %c32 : index
    %18 = arith.remui %tidx, %c32 : index
    scf.for %arg12 = %17 to %c128 step %c4 {
      %19 = arith.muli %18, %c4 : index
      %20 = vector.load %accShmemPtr[%arg12, %19] : memref<128x128xf32, 3>, vector<4xf32>
      vector.store %20, %align_matrixD[%arg12, %19] : memref<128x128xf32>, vector<4xf32>
    }
    gpu.terminator
  }

  // Step 5. Copy D2H
  %5 = gpu.memcpy async [%token] %matrixDHost, %matrixD  : memref<128x128xf32>, memref<128x128xf32>
  gpu.wait [%token]

  // Step 6. Compute on host
  linalg.matmul ins(%matrixAHost, %matrixBHost : memref<128x128xf16>, memref<128x128xf16>) outs(%matrixRefHost : memref<128x128xf32>)
  
  // Step 7. Verify
  %ic1 = arith.constant 1 : i32
  %ic0 = arith.constant 0 : i32
  %tolerance = arith.constant 0.00000001 : f32
  %errorCount, %correctCount = 
  scf.for %i = %hc0 to %hc128 step %hc1 iter_args(%ec1 = %ic0, %cc1 = %ic0) -> (i32,i32) {
    %ec2, %cc2 = 
    scf.for %j = %hc0 to %hc128 step %hc1  iter_args(%ec2 = %ec1, %cc2 = %cc1) -> (i32,i32){
      %v1 = memref.load %matrixRefHost[%i,%j] : memref<128x128xf32>
      %v2 = memref.load %matrixDHost[%i,%j] : memref<128x128xf32>
      %g1 = arith.subf %v1,%v2 : f32
      %g2 = math.absf %g1: f32
      %g3 = arith.cmpf ult, %tolerance, %g2 : f32        
      %ec3, %cc3 = scf.if %g3 -> (i32, i32) {
        %coor = arith.constant dense<-1> : vector<2xi32>
        %i32 = arith.index_cast %i : index to i32
        %j32 = arith.index_cast %j : index to i32
        %coord1 = vector.insert %i32, %coor[0] : i32 into vector<2xi32>
        %coord2 = vector.insert %j32, %coord1[1] : i32 into vector<2xi32>        
        %ec3 = arith.addi %ec2, %ic1 : i32
        scf.yield %ec3, %cc2 : i32, i32
      } else {
        %cc3 = arith.addi %cc2, %ic1 : i32
        scf.yield %ec2, %cc3 : i32, i32
      }
      scf.yield %ec3, %cc3 : i32,i32
    }
    scf.yield %ec2,%cc2 : i32,i32
  }

  vector.print str "Correct Results :"
  vector.print %correctCount : i32
  vector.print str "Incorrect Results :"
  vector.print %errorCount : i32

  return
}
"#,
            custom: r#"module {
  func.func private @printMemrefF32(memref<*xf32>)
  memref.global "private" @accShmem : memref<0xf32, 3> {alignment = 16 : i64}
  func.func @main() {
    %c65536_i32 = arith.constant 65536 : i32
    %c1 = arith.constant 1 : index
    %c4096 = arith.constant 4096 : index
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    %c16 = arith.constant 16 : index
    %c8 = arith.constant 8 : index
    %c128 = arith.constant 128 : index
    %c32 = arith.constant 32 : index
    %c256 = arith.constant 256 : index
    %cst = arith.constant 0.000000e+00 : f32
    %alloc = memref.alloc() : memref<128x128xf16>
    %alloc_0 = memref.alloc() : memref<128x128xf16>
    %alloc_1 = memref.alloc() : memref<128x128xf32>
    %alloc_2 = memref.alloc() : memref<128x128xf32>
    scf.for %arg0 = %c0 to %c128 step %c1 {
      scf.for %arg1 = %c0 to %c128 step %c1 {
        %7 = arith.muli %arg0, %c128 : index
        %8 = arith.addi %7, %arg1 : index
        %9 = arith.divui %8, %c8 : index
        %10 = arith.remui %9, %c16 : index
        %11 = arith.index_cast %10 : index to i32
        %12 = arith.sitofp %11 : i32 to f16
        memref.store %12, %alloc_0[%arg0, %arg1] : memref<128x128xf16>
        %13 = arith.muli %arg1, %c64 : index
        %14 = arith.addi %13, %arg0 : index
        %15 = arith.divui %14, %c8 : index
        %16 = arith.remui %15, %c16 : index
        %17 = arith.index_cast %16 : index to i32
        %18 = arith.sitofp %17 : i32 to f16
        memref.store %18, %alloc[%arg1, %arg0] : memref<128x128xf16>
        memref.store %cst, %alloc_1[%arg0, %arg1] : memref<128x128xf32>
        memref.store %cst, %alloc_2[%arg0, %arg1] : memref<128x128xf32>
      }
    }
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] () : memref<128x128xf16>
    %memref_3, %asyncToken_4 = gpu.alloc async [%0] () : memref<128x128xf16>
    %memref_5, %asyncToken_6 = gpu.alloc async [%0] () : memref<128x128xf32>
    %1 = gpu.memcpy async [%0] %memref, %alloc : memref<128x128xf16>, memref<128x128xf16>
    %2 = gpu.memcpy async [%0] %memref_3, %alloc_0 : memref<128x128xf16>, memref<128x128xf16>
    %cast = memref.cast %memref : memref<128x128xf16> to memref<*xf16>
    %cast_7 = memref.cast %memref_3 : memref<128x128xf16> to memref<*xf16>
    %3 = nvgpu.tma.create.descriptor %cast box[%c128, %c64] : memref<*xf16> -> <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    %4 = nvgpu.tma.create.descriptor %cast_7 box[%c64, %c64] : memref<*xf16> -> <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %c128, %arg10 = %c1, %arg11 = %c1) dynamic_shared_memory_size %c65536_i32 {
      %assume_align = memref.assume_alignment %memref_5, 16 : memref<128x128xf32>
      %c256_9 = arith.constant 256 : index
      %c10000000 = arith.constant 10000000 : index
      %c32768 = arith.constant 32768 : index
      %c320 = arith.constant 320 : index
      %c192 = arith.constant 192 : index
      %c6 = arith.constant 6 : index
      %c5 = arith.constant 5 : index
      %c4 = arith.constant 4 : index
      %c3 = arith.constant 3 : index
      %c7 = arith.constant 7 : index
      %c64_10 = arith.constant 64 : index
      %c1_11 = arith.constant 1 : index
      %c2 = arith.constant 2 : index
      %c0_12 = arith.constant 0 : index
      %c128_13 = arith.constant 128 : index
      %c32_14 = arith.constant 32 : index
      %c16_15 = arith.constant 16 : index
      %c4096_16 = arith.constant 4096 : index
      %c8_17 = arith.constant 8 : index
      %c32768_18 = arith.constant 32768 : index
      %c24576 = arith.constant 24576 : index
      %c16384 = arith.constant 16384 : index
      %c49152 = arith.constant 49152 : index
      %c57344 = arith.constant 57344 : index
      %c40960 = arith.constant 40960 : index
      %thread_id_x = gpu.thread_id x
      %7 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %7[%c0_12][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<2x128x64xf16, #gpu.address_space<workgroup>>
      %view_19 = memref.view %7[%c32768][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<2x64x128xf16, #gpu.address_space<workgroup>>
      %8 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      %c-1_i32 = arith.constant -1 : i32
      %c0_i32_20 = arith.constant 0 : i32
      %c32_i32 = arith.constant 32 : i32
      %c4_i32 = arith.constant 4 : i32
      %9 = nvvm.elect.sync -> i1
      %10 = arith.divui %thread_id_x, %c32_14 : index
      %11 = index.casts %10 : index to i32
      %12 = nvvm.shfl.sync idx %c32_i32, %11, %c0_i32_20, %c-1_i32 : i32 -> i32
      %13 = arith.remui %12, %c4_i32 : i32
      %14 = arith.cmpi eq, %13, %c0_i32_20 : i32
      %15 = arith.andi %14, %9 : i1
      nvgpu.mbarrier.init %8[%c0_12], %c1_11, predicate = %15 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      nvgpu.mbarrier.init %8[%c1_11], %c1_11, predicate = %15 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      nvgpu.tma.prefetch.descriptor %3, predicate = %15 : <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
      nvgpu.tma.prefetch.descriptor %4, predicate = %15 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
      %c0_21 = arith.constant 0 : index
      %view_22 = memref.view %7[%c0_12][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
      %view_23 = memref.view %7[%c32768][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      %view_24 = memref.view %7[%c40960][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.mbarrier.arrive.expect_tx %8[%c0_21], %c32768_18, predicate = %15 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      %16 = arith.muli %c0_21, %c64_10 : index
      nvgpu.tma.async.load %3[%16, %c0_12], %8[%c0_21] to %view_22, predicate = %15 : <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<128x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %4[%c0_12, %16], %8[%c0_21] to %view_23, predicate = %15 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %4[%c64_10, %16], %8[%c0_21] to %view_24, predicate = %15 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
      %c1_25 = arith.constant 1 : index
      %view_26 = memref.view %7[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
      %view_27 = memref.view %7[%c49152][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      %view_28 = memref.view %7[%c57344][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.mbarrier.arrive.expect_tx %8[%c1_25], %c32768_18, predicate = %15 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      %17 = arith.muli %c1_25, %c64_10 : index
      nvgpu.tma.async.load %3[%17, %c0_12], %8[%c1_25] to %view_26, predicate = %15 : <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<128x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %4[%c0_12, %17], %8[%c1_25] to %view_27, predicate = %15 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %4[%c64_10, %17], %8[%c1_25] to %view_28, predicate = %15 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
      %18 = nvgpu.warpgroup.mma.init.accumulator -> <fragmented = vector<128x128xf32>>
      %19 = scf.for %arg12 = %c0_12 to %c2 step %c1_11 iter_args(%arg13 = %18) -> (!nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) {
        %c10000000_29 = arith.constant 10000000 : index
        %false = arith.constant false
        nvgpu.mbarrier.try_wait.parity %8[%arg12], %false, %c10000000_29 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
        %subview = memref.subview %view[%arg12, 0, 0] [1, 128, 64] [1, 1, 1] : memref<2x128x64xf16, #gpu.address_space<workgroup>> to memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
        %subview_30 = memref.subview %view_19[%arg12, 0, 0] [1, 64, 128] [1, 1, 1] : memref<2x64x128xf16, #gpu.address_space<workgroup>> to memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>
        %23 = nvgpu.warpgroup.generate.descriptor %subview, %3 : memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>, <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none> -> <tensor = memref<128x64xf16, 3>>
        %24 = nvgpu.warpgroup.generate.descriptor %subview_30, %4 : memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>, <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none> -> <tensor = memref<64x128xf16, 3>>
        %25 = nvgpu.warpgroup.mma %23, %24, %arg13 {transposeB} : <tensor = memref<128x64xf16, 3>>, <tensor = memref<64x128xf16, 3>>, <fragmented = vector<128x128xf32>> -> <fragmented = vector<128x128xf32>>
        scf.yield %25 : !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
      }
      nvvm.wgmma.wait.group.sync.aligned 0
      %20 = memref.get_global @accShmem : memref<0xf32, 3>
      %reinterpret_cast = memref.reinterpret_cast %20 to offset: [0], sizes: [128, 128], strides: [128, 1] : memref<0xf32, 3> to memref<128x128xf32, 3>
      nvgpu.warpgroup.mma.store %19, %reinterpret_cast : <fragmented = vector<128x128xf32>> to memref<128x128xf32, 3>
      %21 = arith.divui %thread_id_x, %c32_14 : index
      %22 = arith.remui %thread_id_x, %c32_14 : index
      scf.for %arg12 = %21 to %c128_13 step %c4 {
        %23 = arith.muli %22, %c4 : index
        %24 = vector.load %reinterpret_cast[%arg12, %23] : memref<128x128xf32, 3>, vector<4xf32>
        vector.store %24, %assume_align[%arg12, %23] : memref<128x128xf32>, vector<4xf32>
      }
      gpu.terminator
    }
    %5 = gpu.memcpy async [%0] %alloc_1, %memref_5 : memref<128x128xf32>, memref<128x128xf32>
    gpu.wait [%0]
    linalg.matmul ins(%alloc, %alloc_0 : memref<128x128xf16>, memref<128x128xf16>) outs(%alloc_2 : memref<128x128xf32>)
    %c1_i32 = arith.constant 1 : i32
    %c0_i32 = arith.constant 0 : i32
    %cst_8 = arith.constant 9.99999993E-9 : f32
    %6:2 = scf.for %arg0 = %c0 to %c128 step %c1 iter_args(%arg1 = %c0_i32, %arg2 = %c0_i32) -> (i32, i32) {
      %7:2 = scf.for %arg3 = %c0 to %c128 step %c1 iter_args(%arg4 = %arg1, %arg5 = %arg2) -> (i32, i32) {
        %8 = memref.load %alloc_2[%arg0, %arg3] : memref<128x128xf32>
        %9 = memref.load %alloc_1[%arg0, %arg3] : memref<128x128xf32>
        %10 = arith.subf %8, %9 : f32
        %11 = math.absf %10 : f32
        %12 = arith.cmpf ult, %cst_8, %11 : f32
        %13:2 = scf.if %12 -> (i32, i32) {
          %cst_9 = arith.constant dense<-1> : vector<2xi32>
          %14 = arith.index_cast %arg0 : index to i32
          %15 = arith.index_cast %arg3 : index to i32
          %16 = vector.insert %14, %cst_9 [0] : i32 into vector<2xi32>
          %17 = vector.insert %15, %16 [1] : i32 into vector<2xi32>
          %18 = arith.addi %arg4, %c1_i32 : i32
          scf.yield %18, %arg5 : i32, i32
        } else {
          %14 = arith.addi %arg5, %c1_i32 : i32
          scf.yield %arg4, %14 : i32, i32
        }
        scf.yield %13#0, %13#1 : i32, i32
      }
      scf.yield %7#0, %7#1 : i32, i32
    }
    vector.print str "Correct Results :"
    vector.print %6#1 : i32
    vector.print str "Incorrect Results :"
    vector.print %6#0 : i32
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
  "memref.global"() <{alignment = 16 : i64, sym_name = "accShmem", sym_visibility = "private", type = memref<0xf32, 3>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 65536 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4096 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 64 : index}> : () -> index
    %5 = "arith.constant"() <{value = 16 : index}> : () -> index
    %6 = "arith.constant"() <{value = 8 : index}> : () -> index
    %7 = "arith.constant"() <{value = 128 : index}> : () -> index
    %8 = "arith.constant"() <{value = 32 : index}> : () -> index
    %9 = "arith.constant"() <{value = 256 : index}> : () -> index
    %10 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %11 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x128xf16>
    %12 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x128xf16>
    %13 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x128xf32>
    %14 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x128xf32>
    "scf.for"(%3, %7, %1) ({
    ^bb0(%arg24: index):
      "scf.for"(%3, %7, %1) ({
      ^bb0(%arg25: index):
        %115 = "arith.muli"(%arg24, %7) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %116 = "arith.addi"(%115, %arg25) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %117 = "arith.divui"(%116, %6) : (index, index) -> index
        %118 = "arith.remui"(%117, %5) : (index, index) -> index
        %119 = "arith.index_cast"(%118) : (index) -> i32
        %120 = "arith.sitofp"(%119) : (i32) -> f16
        "memref.store"(%120, %12, %arg24, %arg25) : (f16, memref<128x128xf16>, index, index) -> ()
        %121 = "arith.muli"(%arg25, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %122 = "arith.addi"(%121, %arg24) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %123 = "arith.divui"(%122, %6) : (index, index) -> index
        %124 = "arith.remui"(%123, %5) : (index, index) -> index
        %125 = "arith.index_cast"(%124) : (index) -> i32
        %126 = "arith.sitofp"(%125) : (i32) -> f16
        "memref.store"(%126, %11, %arg25, %arg24) : (f16, memref<128x128xf16>, index, index) -> ()
        "memref.store"(%10, %13, %arg24, %arg25) : (f32, memref<128x128xf32>, index, index) -> ()
        "memref.store"(%10, %14, %arg24, %arg25) : (f32, memref<128x128xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %15 = "gpu.wait"() : () -> !gpu.async.token
    %16:2 = "gpu.alloc"(%15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<128x128xf16>, !gpu.async.token)
    %17:2 = "gpu.alloc"(%15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<128x128xf16>, !gpu.async.token)
    %18:2 = "gpu.alloc"(%15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<128x128xf32>, !gpu.async.token)
    %19 = "gpu.memcpy"(%15, %16#0, %11) : (!gpu.async.token, memref<128x128xf16>, memref<128x128xf16>) -> !gpu.async.token
    %20 = "gpu.memcpy"(%15, %17#0, %12) : (!gpu.async.token, memref<128x128xf16>, memref<128x128xf16>) -> !gpu.async.token
    %21 = "memref.cast"(%16#0) : (memref<128x128xf16>) -> memref<*xf16>
    %22 = "memref.cast"(%17#0) : (memref<128x128xf16>) -> memref<*xf16>
    %23 = "nvgpu.tma.create.descriptor"(%21, %7, %4) : (memref<*xf16>, index, index) -> !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    %24 = "nvgpu.tma.create.descriptor"(%22, %4, %4) : (memref<*xf16>, index, index) -> !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    "gpu.launch"(%1, %1, %1, %7, %1, %1, %0) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1>}> ({
    ^bb0(%arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index, %arg17: index, %arg18: index, %arg19: index, %arg20: index):
      %48 = "memref.assume_alignment"(%18#0) <{alignment = 16 : i32}> : (memref<128x128xf32>) -> memref<128x128xf32>
      %49 = "arith.constant"() <{value = 256 : index}> : () -> index
      %50 = "arith.constant"() <{value = 10000000 : index}> : () -> index
      %51 = "arith.constant"() <{value = 32768 : index}> : () -> index
      %52 = "arith.constant"() <{value = 320 : index}> : () -> index
      %53 = "arith.constant"() <{value = 192 : index}> : () -> index
      %54 = "arith.constant"() <{value = 6 : index}> : () -> index
      %55 = "arith.constant"() <{value = 5 : index}> : () -> index
      %56 = "arith.constant"() <{value = 4 : index}> : () -> index
      %57 = "arith.constant"() <{value = 3 : index}> : () -> index
      %58 = "arith.constant"() <{value = 7 : index}> : () -> index
      %59 = "arith.constant"() <{value = 64 : index}> : () -> index
      %60 = "arith.constant"() <{value = 1 : index}> : () -> index
      %61 = "arith.constant"() <{value = 2 : index}> : () -> index
      %62 = "arith.constant"() <{value = 0 : index}> : () -> index
      %63 = "arith.constant"() <{value = 128 : index}> : () -> index
      %64 = "arith.constant"() <{value = 32 : index}> : () -> index
      %65 = "arith.constant"() <{value = 16 : index}> : () -> index
      %66 = "arith.constant"() <{value = 4096 : index}> : () -> index
      %67 = "arith.constant"() <{value = 8 : index}> : () -> index
      %68 = "arith.constant"() <{value = 32768 : index}> : () -> index
      %69 = "arith.constant"() <{value = 24576 : index}> : () -> index
      %70 = "arith.constant"() <{value = 16384 : index}> : () -> index
      %71 = "arith.constant"() <{value = 49152 : index}> : () -> index
      %72 = "arith.constant"() <{value = 57344 : index}> : () -> index
      %73 = "arith.constant"() <{value = 40960 : index}> : () -> index
      %74 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %75 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %76 = "memref.view"(%75, %62) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<2x128x64xf16, #gpu.address_space<workgroup>>
      %77 = "memref.view"(%75, %51) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<2x64x128xf16, #gpu.address_space<workgroup>>
      %78 = "nvgpu.mbarrier.create"() : () -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      %79 = "arith.constant"() <{value = -1 : i32}> : () -> i32
      %80 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %81 = "arith.constant"() <{value = 32 : i32}> : () -> i32
      %82 = "arith.constant"() <{value = 4 : i32}> : () -> i32
      %83 = "nvvm.elect.sync"() : () -> i1
      %84 = "arith.divui"(%74, %64) : (index, index) -> index
      %85 = "index.casts"(%84) : (index) -> i32
      %86 = "nvvm.shfl.sync"(%81, %85, %80, %79) <{kind = #nvvm<shfl_kind idx>}> : (i32, i32, i32, i32) -> i32
      %87 = "arith.remui"(%86, %82) : (i32, i32) -> i32
      %88 = "arith.cmpi"(%87, %80) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %89 = "arith.andi"(%88, %83) : (i1, i1) -> i1
      "nvgpu.mbarrier.init"(%78, %60, %62, %89) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index, i1) -> ()
      "nvgpu.mbarrier.init"(%78, %60, %60, %89) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index, i1) -> ()
      "nvgpu.tma.prefetch.descriptor"(%23, %89) : (!nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, i1) -> ()
      "nvgpu.tma.prefetch.descriptor"(%24, %89) : (!nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, i1) -> ()
      %90 = "arith.constant"() <{value = 0 : index}> : () -> index
      %91 = "memref.view"(%75, %62) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x64xf16, #gpu.address_space<workgroup>>
      %92 = "memref.view"(%75, %51) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
      %93 = "memref.view"(%75, %73) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
      "nvgpu.mbarrier.arrive.expect_tx"(%78, %68, %90, %89) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index, i1) -> ()
      %94 = "arith.muli"(%90, %59) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "nvgpu.tma.async.load"(%91, %78, %23, %94, %62, %90, %89) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 1>}> : (memref<128x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index, i1) -> ()
      "nvgpu.tma.async.load"(%92, %78, %24, %62, %94, %90, %89) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 1>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index, i1) -> ()
      "nvgpu.tma.async.load"(%93, %78, %24, %59, %94, %90, %89) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 1>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index, i1) -> ()
      %95 = "arith.constant"() <{value = 1 : index}> : () -> index
      %96 = "memref.view"(%75, %70) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x64xf16, #gpu.address_space<workgroup>>
      %97 = "memref.view"(%75, %71) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
      %98 = "memref.view"(%75, %72) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
      "nvgpu.mbarrier.arrive.expect_tx"(%78, %68, %95, %89) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index, i1) -> ()
      %99 = "arith.muli"(%95, %59) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "nvgpu.tma.async.load"(%96, %78, %23, %99, %62, %95, %89) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 1>}> : (memref<128x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index, i1) -> ()
      "nvgpu.tma.async.load"(%97, %78, %24, %62, %99, %95, %89) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 1>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index, i1) -> ()
      "nvgpu.tma.async.load"(%98, %78, %24, %59, %99, %95, %89) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 1>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index, i1) -> ()
      %100 = "nvgpu.warpgroup.mma.init.accumulator"() : () -> !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
      %101 = "scf.for"(%62, %61, %60, %100) ({
      ^bb0(%arg22: index, %arg23: !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>):
        %108 = "arith.constant"() <{value = 10000000 : index}> : () -> index
        %109 = "arith.constant"() <{value = false}> : () -> i1
        "nvgpu.mbarrier.try_wait.parity"(%78, %109, %108, %arg22) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, i1, index, index) -> ()
        %110 = "memref.subview"(%76, %arg22) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0, 0>, static_sizes = array<i64: 1, 128, 64>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x128x64xf16, #gpu.address_space<workgroup>>, index) -> memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
        %111 = "memref.subview"(%77, %arg22) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0, 0>, static_sizes = array<i64: 1, 64, 128>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x64x128xf16, #gpu.address_space<workgroup>>, index) -> memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>
        %112 = "nvgpu.warpgroup.generate.descriptor"(%110, %23) : (memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
        %113 = "nvgpu.warpgroup.generate.descriptor"(%111, %24) : (memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> !nvgpu.warpgroup.descriptor<tensor = memref<64x128xf16, 3>>
        %114 = "nvgpu.warpgroup.mma"(%112, %113, %arg23) <{transposeB}> : (!nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>, !nvgpu.warpgroup.descriptor<tensor = memref<64x128xf16, 3>>, !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) -> !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
        "scf.yield"(%114) : (!nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) -> ()
      }) : (index, index, index, !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) -> !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
      "nvvm.wgmma.wait.group.sync.aligned"() <{group = 0 : i64}> : () -> ()
      %102 = "memref.get_global"() <{name = @accShmem}> : () -> memref<0xf32, 3>
      %103 = "memref.reinterpret_cast"(%102) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 128, 128>, static_strides = array<i64: 128, 1>}> : (memref<0xf32, 3>) -> memref<128x128xf32, 3>
      "nvgpu.warpgroup.mma.store"(%101, %103) : (!nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>, memref<128x128xf32, 3>) -> ()
      %104 = "arith.divui"(%74, %64) : (index, index) -> index
      %105 = "arith.remui"(%74, %64) : (index, index) -> index
      "scf.for"(%104, %63, %56) ({
      ^bb0(%arg21: index):
        %106 = "arith.muli"(%105, %56) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %107 = "vector.load"(%103, %arg21, %106) : (memref<128x128xf32, 3>, index, index) -> vector<4xf32>
        "vector.store"(%107, %48, %arg21, %106) : (vector<4xf32>, memref<128x128xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index, i32) -> ()
    %25 = "gpu.memcpy"(%15, %13, %18#0) : (!gpu.async.token, memref<128x128xf32>, memref<128x128xf32>) -> !gpu.async.token
    "gpu.wait"(%15) : (!gpu.async.token) -> ()
    "linalg.matmul"(%11, %12, %14) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg6: f16, %arg7: f16, %arg8: f32):
      %44 = "arith.extf"(%arg6) : (f16) -> f32
      %45 = "arith.extf"(%arg7) : (f16) -> f32
      %46 = "arith.mulf"(%44, %45) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %47 = "arith.addf"(%arg8, %46) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%47) : (f32) -> ()
    }) : (memref<128x128xf16>, memref<128x128xf16>, memref<128x128xf32>) -> ()
    %26 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %27 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %28 = "arith.constant"() <{value = 9.99999993E-9 : f32}> : () -> f32
    %29:2 = "scf.for"(%3, %7, %1, %27, %27) ({
    ^bb0(%arg0: index, %arg1: i32, %arg2: i32):
      %30:2 = "scf.for"(%3, %7, %1, %arg1, %arg2) ({
      ^bb0(%arg3: index, %arg4: i32, %arg5: i32):
        %31 = "memref.load"(%14, %arg0, %arg3) : (memref<128x128xf32>, index, index) -> f32
        %32 = "memref.load"(%13, %arg0, %arg3) : (memref<128x128xf32>, index, index) -> f32
        %33 = "arith.subf"(%31, %32) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        %34 = "math.absf"(%33) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
        %35 = "arith.cmpf"(%28, %34) <{fastmath = #arith.fastmath<none>, predicate = 11 : i64}> : (f32, f32) -> i1
        %36:2 = "scf.if"(%35) ({
          %38 = "arith.constant"() <{value = dense<-1> : vector<2xi32>}> : () -> vector<2xi32>
          %39 = "arith.index_cast"(%arg0) : (index) -> i32
          %40 = "arith.index_cast"(%arg3) : (index) -> i32
          %41 = "vector.insert"(%39, %38) <{static_position = array<i64: 0>}> : (i32, vector<2xi32>) -> vector<2xi32>
          %42 = "vector.insert"(%40, %41) <{static_position = array<i64: 1>}> : (i32, vector<2xi32>) -> vector<2xi32>
          %43 = "arith.addi"(%arg4, %26) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "scf.yield"(%43, %arg5) : (i32, i32) -> ()
        }, {
          %37 = "arith.addi"(%arg5, %26) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
          "scf.yield"(%arg4, %37) : (i32, i32) -> ()
        }) : (i1) -> (i32, i32)
        "scf.yield"(%36#0, %36#1) : (i32, i32) -> ()
      }) : (index, index, index, i32, i32) -> (i32, i32)
      "scf.yield"(%30#0, %30#1) : (i32, i32) -> ()
    }) : (index, index, index, i32, i32) -> (i32, i32)
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Correct Results :"}> : () -> ()
    "vector.print"(%29#1) <{punctuation = #vector.punctuation<newline>}> : (i32) -> ()
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Incorrect Results :"}> : () -> ()
    "vector.print"(%29#0) <{punctuation = #vector.punctuation<newline>}> : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_12 {
            input: r#"llvm.func @nvvm_tcgen05_mma_sp_mxf8f6f4_block_scale_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_sp_mxf8f6f4_block_scale_cta_2(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_2(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_sp_mxf4nvf4_block_scale_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_sp_mxf4nvf4_block_scale_cta_2(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>, %spmetadata: !llvm.ptr<6>) {

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.sp.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_sp_mxf8f6f4_block_scale_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_sp_mxf8f6f4_block_scale_cta_2(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_2(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_sp_mxf4nvf4_block_scale_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_sp_mxf4nvf4_block_scale_cta_2(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.sp.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_mxf8f6f4_block_scale_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg45: !llvm.ptr<6>, %arg46: i64, %arg47: i64, %arg48: i64, %arg49: i32, %arg50: i1, %arg51: !llvm.ptr<6>, %arg52: !llvm.ptr<6>, %arg53: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg45, %arg46, %arg48, %arg49, %arg50, %arg53, %arg51, %arg52) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_mxf8f6f4_block_scale_cta_2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: !llvm.ptr<6>, %arg37: i64, %arg38: i64, %arg39: i64, %arg40: i32, %arg41: i1, %arg42: !llvm.ptr<6>, %arg43: !llvm.ptr<6>, %arg44: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg36, %arg37, %arg39, %arg40, %arg41, %arg44, %arg42, %arg43) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg27: !llvm.ptr<6>, %arg28: i64, %arg29: i64, %arg30: i64, %arg31: i32, %arg32: i1, %arg33: !llvm.ptr<6>, %arg34: !llvm.ptr<6>, %arg35: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg27, %arg28, %arg30, %arg31, %arg32, %arg35, %arg33, %arg34) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_mxf4_block_scale_cta_2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg18: !llvm.ptr<6>, %arg19: i64, %arg20: i64, %arg21: i64, %arg22: i32, %arg23: i1, %arg24: !llvm.ptr<6>, %arg25: !llvm.ptr<6>, %arg26: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg18, %arg19, %arg21, %arg22, %arg23, %arg26, %arg24, %arg25) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_mxf4nvf4_block_scale_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: !llvm.ptr<6>, %arg10: i64, %arg11: i64, %arg12: i64, %arg13: i32, %arg14: i1, %arg15: !llvm.ptr<6>, %arg16: !llvm.ptr<6>, %arg17: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg9, %arg10, %arg12, %arg13, %arg14, %arg17, %arg15, %arg16) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_mxf4nvf4_block_scale_cta_2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>, %arg8: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.sp.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg8, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_13 {
            input: r#"llvm.func @llvm_nvvm_tcgen05_fence() {
  nvvm.tcgen05.fence #nvvm.tcgen05_fence<before>

  nvvm.tcgen05.fence #nvvm.tcgen05_fence<after>

  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_wait() {
  nvvm.tcgen05.wait #nvvm.tcgen05_wait<load>

  nvvm.tcgen05.wait #nvvm.tcgen05_wait<store>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_tcgen05_fence() {
    nvvm.tcgen05.fence <before>
    nvvm.tcgen05.fence <after>
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_wait() {
    nvvm.tcgen05.wait <load>
    nvvm.tcgen05.wait <store>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_fence", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.tcgen05.fence"() <{kind = #nvvm.tcgen05_fence<before>}> : () -> ()
    "nvvm.tcgen05.fence"() <{kind = #nvvm.tcgen05_fence<after>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_wait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.tcgen05.wait"() <{kind = #nvvm.tcgen05_wait<load>}> : () -> ()
    "nvvm.tcgen05.wait"() <{kind = #nvvm.tcgen05_wait<store>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_14 {
            input: r#"llvm.func @tcgen05_mma_smem_desc_test(%startAddr: i32, %leadingDimOffset: i32, %strideDimOffset: i32,
                                      %baseOffset: i8, %leadingDimMode: i1, %swizzleMode: i8) -> i64 {
  %desc = nvvm.tcgen05.mma_smem_desc (%startAddr, %leadingDimOffset, %strideDimOffset, %baseOffset, %leadingDimMode, %swizzleMode) : (i32, i32, i32, i8, i1, i8) -> i64
  llvm.return %desc : i64
}
"#,
            custom: r#"module {
  llvm.func @tcgen05_mma_smem_desc_test(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i8, %arg4: i1, %arg5: i8) -> i64 {
    %0 = nvvm.tcgen05.mma_smem_desc(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (i32, i32, i32, i8, i1, i8) -> i64
    llvm.return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (i32, i32, i32, i8, i1, i8)>, linkage = #llvm.linkage<external>, sym_name = "tcgen05_mma_smem_desc_test", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i8, %arg4: i1, %arg5: i8):
    %0 = "nvvm.tcgen05.mma_smem_desc"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (i32, i32, i32, i8, i1, i8) -> i64
    "llvm.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_15 {
            input: r#"// Test valid architectures work

// Valid case on sm_100a
gpu.module @valid_f16x2_rs_sm_100a [#nvvm.target<chip = "sm_100a">] {
  func.func @convert_rs() {
    %f1 = llvm.mlir.constant(1.0 : f32) : f32
    %f2 = llvm.mlir.constant(2.0 : f32) : f32
    %rbits = llvm.mlir.constant(0x12345678 : i32) : i32
    %res = nvvm.convert.f32x2.to.f16x2 %f1, %f2, %rbits {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xf16>
    return
  }
}

// Valid case on sm_103a
gpu.module @valid_bf16x2_rs_sm_103a [#nvvm.target<chip = "sm_103a">] {
  func.func @convert_rs() {
    %f1 = llvm.mlir.constant(1.0 : f32) : f32
    %f2 = llvm.mlir.constant(2.0 : f32) : f32
    %rbits = llvm.mlir.constant(0 : i32) : i32
    %res = nvvm.convert.f32x2.to.bf16x2 %f1, %f2, %rbits {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xbf16>
    return
  }
}
"#,
            custom: r#"module {
  gpu.module @valid_f16x2_rs_sm_100a [#nvvm.target<chip = "sm_100a">] {
    func.func @convert_rs() {
      %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
      %1 = llvm.mlir.constant(2.000000e+00 : f32) : f32
      %2 = llvm.mlir.constant(305419896 : i32) : i32
      %3 = nvvm.convert.f32x2.to.f16x2 %0, %1, %2 {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xf16>
      return
    }
  }
  gpu.module @valid_bf16x2_rs_sm_103a [#nvvm.target<chip = "sm_103a">] {
    func.func @convert_rs() {
      %0 = llvm.mlir.constant(1.000000e+00 : f32) : f32
      %1 = llvm.mlir.constant(2.000000e+00 : f32) : f32
      %2 = llvm.mlir.constant(0 : i32) : i32
      %3 = nvvm.convert.f32x2.to.bf16x2 %0, %1, %2 {rnd = #nvvm.fp_rnd_mode<rs>} : vector<2xbf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "valid_f16x2_rs_sm_100a", targets = [#nvvm.target<chip = "sm_100a">]}> ({
    "func.func"() <{function_type = () -> (), sym_name = "convert_rs"}> ({
      %4 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %5 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      %6 = "llvm.mlir.constant"() <{value = 305419896 : i32}> : () -> i32
      %7 = "nvvm.convert.f32x2.to.f16x2"(%4, %5, %6) <{relu = false, rnd = #nvvm.fp_rnd_mode<rs>, sat = #nvvm.sat_mode<none>}> : (f32, f32, i32) -> vector<2xf16>
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "valid_bf16x2_rs_sm_103a", targets = [#nvvm.target<chip = "sm_103a">]}> ({
    "func.func"() <{function_type = () -> (), sym_name = "convert_rs"}> ({
      %0 = "llvm.mlir.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %1 = "llvm.mlir.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      %2 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
      %3 = "nvvm.convert.f32x2.to.bf16x2"(%0, %1, %2) <{relu = false, rnd = #nvvm.fp_rnd_mode<rs>, sat = #nvvm.sat_mode<none>}> : (f32, f32, i32) -> vector<2xbf16>
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_16 {
            input: r#"gpu.module @main_kernel {

  gpu.func @main_kernel(%arg0: !nvgpu.tensormap.descriptor<
        tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, 
        oob = zero, interleave = none>) kernel attributes 
        { gpu.known_block_size = array<i32: 128, 1, 1>, 
          gpu.known_grid_size = array<i32: 1, 1, 1>
        } 
  {
    %c0 = arith.constant 0 : index
    %0 = gpu.thread_id x
    %1 = arith.cmpi eq, %0, %c0 : index
    %2 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
    %view = memref.view %2[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x32xf32, #gpu.address_space<workgroup>>
    nvgpu.tma.async.store %view to %arg0[%c0, %c0], predicate = %1 : memref<128x32xf32, #gpu.address_space<workgroup>> -> <tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
    nvvm.cp.async.bulk.commit.group
    nvvm.cp.async.bulk.wait_group 0
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @main_kernel {
    gpu.func @main_kernel(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>) kernel attributes {gpu.known_block_size = array<i32: 128, 1, 1>, gpu.known_grid_size = array<i32: 1, 1, 1>} {
      %c0 = arith.constant 0 : index
      %thread_id_x = gpu.thread_id x
      %0 = arith.cmpi eq, %thread_id_x, %c0 : index
      %1 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %1[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x32xf32, #gpu.address_space<workgroup>>
      nvgpu.tma.async.store %view to %arg0[%c0, %c0], predicate = %0 : memref<128x32xf32, #gpu.address_space<workgroup>> -> <tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
      nvvm.cp.async.bulk.commit.group
      nvvm.cp.async.bulk.wait_group 0
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "main_kernel"}> ({
    "gpu.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>) -> (), kernel}> ({
    ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %2 = "arith.cmpi"(%1, %0) <{predicate = 0 : i64}> : (index, index) -> i1
      %3 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %4 = "memref.view"(%3, %0) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x32xf32, #gpu.address_space<workgroup>>
      "nvgpu.tma.async.store"(%4, %arg0, %0, %0, %2) <{operandSegmentSizes = array<i32: 1, 1, 2, 1>}> : (memref<128x32xf32, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, index, index, i1) -> ()
      "nvvm.cp.async.bulk.commit.group"() : () -> ()
      "nvvm.cp.async.bulk.wait_group"() <{group = 0 : i32}> : () -> ()
      "gpu.return"() : () -> ()
    }) {gpu.known_block_size = array<i32: 128, 1, 1>, gpu.known_grid_size = array<i32: 1, 1, 1>, sym_name = "main_kernel"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_17 {
            input: r#"// f32 sqrt — all 8 forms (4 rounding modes × 2 ftz states).
llvm.func @sqrt_f32(%a : f32) -> f32 {
  %r1 = nvvm.sqrt %a  {rnd = #nvvm.fp_rnd_mode<rn>} : f32
  %r2 = nvvm.sqrt %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
  %r3 = nvvm.sqrt %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
  %r4 = nvvm.sqrt %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
  %r5 = nvvm.sqrt %r4 {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f32
  %r6 = nvvm.sqrt %r5 {rnd = #nvvm.fp_rnd_mode<rz>, ftz = true} : f32
  %r7 = nvvm.sqrt %r6 {rnd = #nvvm.fp_rnd_mode<rm>, ftz = true} : f32
  %r8 = nvvm.sqrt %r7 {rnd = #nvvm.fp_rnd_mode<rp>, ftz = true} : f32
  llvm.return %r8 : f32
}

// f64 sqrt — all 4 forms (4 rounding modes, no ftz).
llvm.func @sqrt_f64(%a : f64) -> f64 {
  %r1 = nvvm.sqrt %a  {rnd = #nvvm.fp_rnd_mode<rn>} : f64
  %r2 = nvvm.sqrt %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
  %r3 = nvvm.sqrt %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
  %r4 = nvvm.sqrt %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
  llvm.return %r4 : f64
}

// sqrt.approx — 2 forms.
llvm.func @sqrt_approx(%a : f32) -> f32 {
  %r1 = nvvm.sqrt.approx %a  : f32
  %r2 = nvvm.sqrt.approx %r1 {ftz = true} : f32
  llvm.return %r2 : f32
}
"#,
            custom: r#"module {
  llvm.func @sqrt_f32(%arg0: f32) -> f32 {
    %0 = nvvm.sqrt %arg0 {rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %1 = nvvm.sqrt %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %2 = nvvm.sqrt %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %3 = nvvm.sqrt %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %4 = nvvm.sqrt %3 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %5 = nvvm.sqrt %4 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %6 = nvvm.sqrt %5 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %7 = nvvm.sqrt %6 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>} : f32
    llvm.return %7 : f32
  }
  llvm.func @sqrt_f64(%arg0: f64) -> f64 {
    %0 = nvvm.sqrt %arg0 {rnd = #nvvm.fp_rnd_mode<rn>} : f64
    %1 = nvvm.sqrt %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
    %2 = nvvm.sqrt %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
    %3 = nvvm.sqrt %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
    llvm.return %3 : f64
  }
  llvm.func @sqrt_approx(%arg0: f32) -> f32 {
    %0 = nvvm.sqrt.approx %arg0 : f32
    %1 = nvvm.sqrt.approx %0 {ftz = true} : f32
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "sqrt_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32):
    %6 = "nvvm.sqrt"(%arg2) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32) -> f32
    %7 = "nvvm.sqrt"(%6) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32) -> f32
    %8 = "nvvm.sqrt"(%7) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32) -> f32
    %9 = "nvvm.sqrt"(%8) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32) -> f32
    %10 = "nvvm.sqrt"(%9) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32) -> f32
    %11 = "nvvm.sqrt"(%10) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32) -> f32
    %12 = "nvvm.sqrt"(%11) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32) -> f32
    %13 = "nvvm.sqrt"(%12) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32) -> f32
    "llvm.return"(%13) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64)>, linkage = #llvm.linkage<external>, sym_name = "sqrt_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f64):
    %2 = "nvvm.sqrt"(%arg1) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f64) -> f64
    %3 = "nvvm.sqrt"(%2) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f64) -> f64
    %4 = "nvvm.sqrt"(%3) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f64) -> f64
    %5 = "nvvm.sqrt"(%4) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f64) -> f64
    "llvm.return"(%5) : (f64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "sqrt_approx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.sqrt.approx"(%arg0) <{ftz = false}> : (f32) -> f32
    %1 = "nvvm.sqrt.approx"(%0) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_18 {
            input: r#"llvm.func @clusterlaunchcontrol_try_cancel(%addr: !llvm.ptr<3>, %mbar: !llvm.ptr<3>) {
  nvvm.clusterlaunchcontrol.try.cancel %addr, %mbar
  llvm.return
}

llvm.func @clusterlaunchcontrol_try_cancel_multicast(%addr: !llvm.ptr<3>, %mbar: !llvm.ptr<3>) {
  nvvm.clusterlaunchcontrol.try.cancel multicast, %addr, %mbar
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_is_canceled(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = is_canceled, %try_cancel_response : i1
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_x(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_x, %try_cancel_response : i32
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_y(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_y, %try_cancel_response : i32
  llvm.return
}

llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_z(%try_cancel_response: i128) {
  %res = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_z, %try_cancel_response : i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @clusterlaunchcontrol_try_cancel(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    nvvm.clusterlaunchcontrol.try.cancel %arg0, %arg1
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_try_cancel_multicast(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    nvvm.clusterlaunchcontrol.try.cancel multicast, %arg0, %arg1
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_is_canceled(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = is_canceled, %arg0 : i1
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_x(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_x, %arg0 : i32
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_y(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_y, %arg0 : i32
    llvm.return
  }
  llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_z(%arg0: i128) {
    %0 = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_z, %arg0 : i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_try_cancel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr<3>, %arg7: !llvm.ptr<3>):
    "nvvm.clusterlaunchcontrol.try.cancel"(%arg6, %arg7) : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_try_cancel_multicast", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<3>, %arg5: !llvm.ptr<3>):
    "nvvm.clusterlaunchcontrol.try.cancel"(%arg4, %arg5) <{multicast}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_is_canceled", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: i128):
    %3 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg3) <{query_type = #nvvm<cluster_launch_control_query_type is_canceled>}> : (i128) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_get_first_cta_id_x", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: i128):
    %2 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg2) <{query_type = #nvvm<cluster_launch_control_query_type get_first_cta_id_x>}> : (i128) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_get_first_cta_id_y", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i128):
    %1 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg1) <{query_type = #nvvm<cluster_launch_control_query_type get_first_cta_id_y>}> : (i128) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i128)>, linkage = #llvm.linkage<external>, sym_name = "clusterlaunchcontrol_query_cancel_get_first_cta_id_z", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i128):
    %0 = "nvvm.clusterlaunchcontrol.query.cancel"(%arg0) <{query_type = #nvvm<cluster_launch_control_query_type get_first_cta_id_z>}> : (i128) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_19 {
            input: r#"llvm.func @tma_bulk_prefetch(%src : !llvm.ptr<1>, %size : i32, %ch : i64) {
  nvvm.cp.async.bulk.prefetch %src, %size : !llvm.ptr<1>
  nvvm.cp.async.bulk.prefetch %src, %size l2_cache_hint = %ch : !llvm.ptr<1>
  llvm.return
}

llvm.func @tma_prefetch_1d(%tma_desc : !llvm.ptr, %d0 : i32, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0] : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0] l2_cache_hint = %ch : !llvm.ptr
  llvm.return
}

llvm.func @tma_prefetch_2d(%tma_desc : !llvm.ptr, %d0 : i32, %d1 : i32, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1] {mode = #nvvm.tma_load_mode<tile>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1] l2_cache_hint = %ch : !llvm.ptr
  llvm.return
}

llvm.func @tma_prefetch_3d(%tma_desc : !llvm.ptr, %d0 : i32, %d1 : i32, %d2 : i32, %off0 : i16, %off1 : i16, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] l2_cache_hint = %ch : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  llvm.return
}

llvm.func @tma_prefetch_4d(%tma_desc : !llvm.ptr, %d0 : i32, %d1 : i32, %d2 : i32, %d3 : i32, %off0 : i16, %off1 : i16, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] l2_cache_hint = %ch : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  llvm.return
}

llvm.func @tma_prefetch_5d(%tma_desc : !llvm.ptr, %d0 : i32, %d1 : i32, %d2 : i32, %d3 : i32, %d4 : i32, %off0 : i16, %off1 : i16, %off2 : i16, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] l2_cache_hint = %ch : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] im2col[%off0, %off1, %off2] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] im2col[%off0, %off1, %off2] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2, %d3, %d4] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  llvm.return
}

llvm.func @tma_prefetch_gather4_2d(%tma_desc : !llvm.ptr, %x0 : i32, %y1 : i32, %y2 : i32, %y3 : i32, %y4 : i32, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%x0, %y1, %y2, %y3, %y4] {mode = #nvvm.tma_load_mode<tile_gather4>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%x0, %y1, %y2, %y3, %y4] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<tile_gather4>} : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tma_bulk_prefetch(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i64) {
    nvvm.cp.async.bulk.prefetch %arg0, %arg1 : <1>
    nvvm.cp.async.bulk.prefetch %arg0, %arg1 l2_cache_hint = %arg2 : <1>
    llvm.return
  }
  llvm.func @tma_prefetch_1d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1] : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1] l2_cache_hint = %arg2 : !llvm.ptr
    llvm.return
  }
  llvm.func @tma_prefetch_2d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2] : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2] l2_cache_hint = %arg3 : !llvm.ptr
    llvm.return
  }
  llvm.func @tma_prefetch_3d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i16, %arg5: i16, %arg6: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] l2_cache_hint = %arg6 : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4] l2_cache_hint = %arg6 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] l2_cache_hint = %arg6 {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] l2_cache_hint = %arg6 {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    llvm.return
  }
  llvm.func @tma_prefetch_4d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i16, %arg6: i16, %arg7: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] l2_cache_hint = %arg7 : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] im2col[%arg5, %arg6] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] im2col[%arg5, %arg6] l2_cache_hint = %arg7 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] im2col[%arg5, %arg6] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] im2col[%arg5, %arg6] l2_cache_hint = %arg7 {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] im2col[%arg5, %arg6] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4] im2col[%arg5, %arg6] l2_cache_hint = %arg7 {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    llvm.return
  }
  llvm.func @tma_prefetch_5d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i16, %arg7: i16, %arg8: i16, %arg9: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] l2_cache_hint = %arg9 : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] im2col[%arg6, %arg7, %arg8] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] im2col[%arg6, %arg7, %arg8] l2_cache_hint = %arg9 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] im2col[%arg6, %arg7] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] im2col[%arg6, %arg7] l2_cache_hint = %arg9 {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] im2col[%arg6, %arg7] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] im2col[%arg6, %arg7] l2_cache_hint = %arg9 {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    llvm.return
  }
  llvm.func @tma_prefetch_gather4_2d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] {mode = #nvvm.tma_load_mode<tile_gather4>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3, %arg4, %arg5] l2_cache_hint = %arg6 {mode = #nvvm.tma_load_mode<tile_gather4>} : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_bulk_prefetch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg39: !llvm.ptr<1>, %arg40: i32, %arg41: i64):
    "nvvm.cp.async.bulk.prefetch"(%arg39, %arg40) : (!llvm.ptr<1>, i32) -> ()
    "nvvm.cp.async.bulk.prefetch"(%arg39, %arg40, %arg41) : (!llvm.ptr<1>, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_1d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: !llvm.ptr, %arg37: i32, %arg38: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg36, %arg37) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (!llvm.ptr, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg36, %arg37, %arg38) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 0, 1>}> : (!llvm.ptr, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg32: !llvm.ptr, %arg33: i32, %arg34: i32, %arg35: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg32, %arg33, %arg34) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 2, 0, 0>}> : (!llvm.ptr, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg32, %arg33, %arg34, %arg35) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 2, 0, 1>}> : (!llvm.ptr, i32, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, i32, i16, i16, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_3d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg25: !llvm.ptr, %arg26: i32, %arg27: i32, %arg28: i32, %arg29: i16, %arg30: i16, %arg31: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 3, 0, 0>}> : (!llvm.ptr, i32, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28, %arg31) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 3, 0, 1>}> : (!llvm.ptr, i32, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28, %arg29) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 3, 1, 0>}> : (!llvm.ptr, i32, i32, i32, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28, %arg29, %arg31) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 3, 1, 1>}> : (!llvm.ptr, i32, i32, i32, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28, %arg29, %arg30) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 3, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28, %arg29, %arg30, %arg31) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 3, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i16, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28, %arg29, %arg30) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 3, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg25, %arg26, %arg27, %arg28, %arg29, %arg30, %arg31) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 3, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i16, i16, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, i32, i32, i16, i16, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_4d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg17: !llvm.ptr, %arg18: i32, %arg19: i32, %arg20: i32, %arg21: i32, %arg22: i16, %arg23: i16, %arg24: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 4, 0, 0>}> : (!llvm.ptr, i32, i32, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21, %arg24) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 4, 0, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 4, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23, %arg24) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 4, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i16, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 4, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23, %arg24) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 4, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i16, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 4, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23, %arg24) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 4, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i16, i16, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, i32, i32, i32, i16, i16, i16, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_5d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: !llvm.ptr, %arg8: i32, %arg9: i32, %arg10: i32, %arg11: i32, %arg12: i32, %arg13: i16, %arg14: i16, %arg15: i16, %arg16: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 5, 0, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg16) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 5, 0, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 5, 3, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i16, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15, %arg16) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 5, 3, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i16, i16, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 5, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg16) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 5, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i16, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 5, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg16) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 5, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i16, i16, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, i32, i32, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_gather4_2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{mode = #nvvm.tma_load_mode<tile_gather4>, operandSegmentSizes = array<i32: 1, 5, 0, 0>}> : (!llvm.ptr, i32, i32, i32, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{mode = #nvvm.tma_load_mode<tile_gather4>, operandSegmentSizes = array<i32: 1, 5, 0, 1>}> : (!llvm.ptr, i32, i32, i32, i32, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_20 {
            input: r#"llvm.func @nvvm_tcgen05_mma_ws(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1) {

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_ws_zero_col_mask(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %zero_col_mask: i64) {

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f16>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<tf32>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<f8f6f4>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma.ws %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %zero_col_mask
  {kind = #nvvm.tcgen05_mma_kind<i8>,
   collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>,
   collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_ws(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i32, %arg4: i1) {
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_ws_zero_col_mask(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i32, %arg4: i1, %arg5: i64) {
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma.ws %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 {collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_ws", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr<6>, %arg7: i64, %arg8: i64, %arg9: i32, %arg10: i1):
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "nvvm.tcgen05.mma.ws"(%arg6, %arg7, %arg8, %arg9, %arg10) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i32, i1, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_ws_zero_col_mask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i32, %arg4: i1, %arg5: i64):
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b0>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f16>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<tf32>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<f8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma.ws"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{collectorBBuffer = #nvvm.tcgen05_mma_collectorb<b1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, kind = #nvvm.tcgen05_mma_kind<i8>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_21 {
            input: r#"llvm.func @nvvm_tcgen05_ld_32x32b_min(%addr : !llvm.ptr<6>) {


  %data, %redval = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x i32>, i32

  %data1, %redval1 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x i32>, i32

  %data2, %redval2 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x i32>, i32

  %data3, %redval3 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x i32>, i32

  %data4, %redval4 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x i32>, i32

  %data5, %redval5 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x i32>, i32

  %data6, %redval6 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x i32>, i32

  %data7, %redval7 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x f32>, f32
  llvm.return
}

llvm.func @nvvm_tcgen05_ld_32x32b_max(%addr : !llvm.ptr<6>) {


  %data, %redval = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x i32>, i32

  %data1, %redval1 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x i32>, i32

  %data2, %redval2 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x i32>, i32

  %data3, %redval3 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x i32>, i32

  %data4, %redval4 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x i32>, i32

  %data5, %redval5 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x i32>, i32

  %data6, %redval6 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x i32>, i32

  %data7, %redval7 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x f32>, f32
  llvm.return
}

llvm.func @nvvm_tcgen05_ld_32x32b_min_abs_nan(%addr : !llvm.ptr<6>) {


  %data7, %redval7 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red min %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<128 x f32>, f32
  llvm.return
}

llvm.func @nvvm_tcgen05_ld_32x32b_max_abs_nan(%addr : !llvm.ptr<6>) {


  %data7, %redval7 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red max %addr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, abs, nan} : vector<128 x f32>, f32
  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2_min(%addr : !llvm.ptr<6>) {

  %offset = llvm.mlir.constant(0: i64) : i64


  %data, %redval = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2 x i32>, i32

  %data1, %redval1 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4 x i32>, i32

  %data2, %redval2 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8 x i32>, i32

  %data3, %redval3 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16 x i32>, i32

  %data4, %redval4 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32 x i32>, i32

  %data5, %redval5 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64 x i32>, i32

  %data6, %redval6 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128 x i32>, i32

  %data7, %redval7 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128 x f32>, f32
  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2_max(%addr : !llvm.ptr<6>) {

  %offset = llvm.mlir.constant(0: i64) : i64


  %data, %redval = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2 x i32>, i32

  %data1, %redval1 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4 x i32>, i32

  %data2, %redval2 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8 x i32>, i32

  %data3, %redval3 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16 x i32>, i32

  %data4, %redval4 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32 x i32>, i32

  %data5, %redval5 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64 x i32>, i32

  %data6, %redval6 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128 x i32>, i32

  %data7, %redval7 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128 x f32>, f32
  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2_min_nan_abs(%addr : !llvm.ptr<6>) {

  %offset = llvm.mlir.constant(0: i64) : i64

  %data7, %redval7 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red min %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<128 x f32>, f32
  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2_max_nan_abs(%addr : !llvm.ptr<6>) {

  %offset = llvm.mlir.constant(0: i64) : i64

  %data7, %redval7 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<2 x f32>, f32

  %data8, %redval8 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<4 x f32>, f32

  %data9, %redval9 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<8 x f32>, f32

  %data10, %redval10 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<16 x f32>, f32

  %data11, %redval11 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<32 x f32>, f32

  %data12, %redval12 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<64 x f32>, f32

  %data13, %redval13 = nvvm.tcgen05.ld.red max %addr, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, nan, abs} : vector<128 x f32>, f32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_32x32b_min(%arg0: !llvm.ptr<6>) {
    %data, %redVal = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xi32>, i32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xi32>, i32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xi32>, i32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xi32>, i32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xi32>, i32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xi32>, i32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xi32>, i32
    %data_12, %redVal_13 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xf32>, f32
    %data_14, %redVal_15 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xf32>, f32
    %data_16, %redVal_17 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xf32>, f32
    %data_18, %redVal_19 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xf32>, f32
    %data_20, %redVal_21 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xf32>, f32
    %data_22, %redVal_23 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xf32>, f32
    %data_24, %redVal_25 = nvvm.tcgen05.ld.red min %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xf32>, f32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_32x32b_max(%arg0: !llvm.ptr<6>) {
    %data, %redVal = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xi32>, i32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xi32>, i32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xi32>, i32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xi32>, i32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xi32>, i32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xi32>, i32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xi32>, i32
    %data_12, %redVal_13 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xf32>, f32
    %data_14, %redVal_15 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xf32>, f32
    %data_16, %redVal_17 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xf32>, f32
    %data_18, %redVal_19 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xf32>, f32
    %data_20, %redVal_21 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xf32>, f32
    %data_22, %redVal_23 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xf32>, f32
    %data_24, %redVal_25 = nvvm.tcgen05.ld.red max %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xf32>, f32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_32x32b_min_abs_nan(%arg0: !llvm.ptr<6>) {
    %data, %redVal = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xf32>, f32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xf32>, f32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xf32>, f32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xf32>, f32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xf32>, f32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xf32>, f32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red min %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xf32>, f32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_32x32b_max_abs_nan(%arg0: !llvm.ptr<6>) {
    %data, %redVal = nvvm.tcgen05.ld.red max %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xf32>, f32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red max %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xf32>, f32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red max %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xf32>, f32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red max %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xf32>, f32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red max %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xf32>, f32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red max %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xf32>, f32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red max %arg0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xf32>, f32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2_min(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    %data, %redVal = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xi32>, i32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xi32>, i32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xi32>, i32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xi32>, i32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xi32>, i32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xi32>, i32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xi32>, i32
    %data_12, %redVal_13 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xf32>, f32
    %data_14, %redVal_15 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xf32>, f32
    %data_16, %redVal_17 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xf32>, f32
    %data_18, %redVal_19 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xf32>, f32
    %data_20, %redVal_21 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xf32>, f32
    %data_22, %redVal_23 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xf32>, f32
    %data_24, %redVal_25 = nvvm.tcgen05.ld.red min %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xf32>, f32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2_max(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    %data, %redVal = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xi32>, i32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xi32>, i32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xi32>, i32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xi32>, i32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xi32>, i32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xi32>, i32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xi32>, i32
    %data_12, %redVal_13 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xf32>, f32
    %data_14, %redVal_15 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xf32>, f32
    %data_16, %redVal_17 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xf32>, f32
    %data_18, %redVal_19 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xf32>, f32
    %data_20, %redVal_21 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xf32>, f32
    %data_22, %redVal_23 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xf32>, f32
    %data_24, %redVal_25 = nvvm.tcgen05.ld.red max %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xf32>, f32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2_min_nan_abs(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    %data, %redVal = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xf32>, f32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xf32>, f32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xf32>, f32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xf32>, f32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xf32>, f32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xf32>, f32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red min %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xf32>, f32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2_max_nan_abs(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    %data, %redVal = nvvm.tcgen05.ld.red max %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xf32>, f32
    %data_0, %redVal_1 = nvvm.tcgen05.ld.red max %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xf32>, f32
    %data_2, %redVal_3 = nvvm.tcgen05.ld.red max %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xf32>, f32
    %data_4, %redVal_5 = nvvm.tcgen05.ld.red max %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xf32>, f32
    %data_6, %redVal_7 = nvvm.tcgen05.ld.red max %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xf32>, f32
    %data_8, %redVal_9 = nvvm.tcgen05.ld.red max %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xf32>, f32
    %data_10, %redVal_11 = nvvm.tcgen05.ld.red max %arg0, %0 {abs, nan, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xf32>, f32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_min", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: !llvm.ptr<6>):
    %74:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xi32>, i32)
    %75:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xi32>, i32)
    %76:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xi32>, i32)
    %77:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xi32>, i32)
    %78:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xi32>, i32)
    %79:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xi32>, i32)
    %80:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xi32>, i32)
    %81:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xf32>, f32)
    %82:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xf32>, f32)
    %83:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xf32>, f32)
    %84:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xf32>, f32)
    %85:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xf32>, f32)
    %86:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xf32>, f32)
    %87:2 = "nvvm.tcgen05.ld.red"(%arg7) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_max", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr<6>):
    %60:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xi32>, i32)
    %61:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xi32>, i32)
    %62:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xi32>, i32)
    %63:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xi32>, i32)
    %64:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xi32>, i32)
    %65:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xi32>, i32)
    %66:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xi32>, i32)
    %67:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xf32>, f32)
    %68:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xf32>, f32)
    %69:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xf32>, f32)
    %70:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xf32>, f32)
    %71:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xf32>, f32)
    %72:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xf32>, f32)
    %73:2 = "nvvm.tcgen05.ld.red"(%arg6) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_min_abs_nan", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: !llvm.ptr<6>):
    %53:2 = "nvvm.tcgen05.ld.red"(%arg5) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xf32>, f32)
    %54:2 = "nvvm.tcgen05.ld.red"(%arg5) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xf32>, f32)
    %55:2 = "nvvm.tcgen05.ld.red"(%arg5) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xf32>, f32)
    %56:2 = "nvvm.tcgen05.ld.red"(%arg5) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xf32>, f32)
    %57:2 = "nvvm.tcgen05.ld.red"(%arg5) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xf32>, f32)
    %58:2 = "nvvm.tcgen05.ld.red"(%arg5) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xf32>, f32)
    %59:2 = "nvvm.tcgen05.ld.red"(%arg5) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_max_abs_nan", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<6>):
    %46:2 = "nvvm.tcgen05.ld.red"(%arg4) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<2xf32>, f32)
    %47:2 = "nvvm.tcgen05.ld.red"(%arg4) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<4xf32>, f32)
    %48:2 = "nvvm.tcgen05.ld.red"(%arg4) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<8xf32>, f32)
    %49:2 = "nvvm.tcgen05.ld.red"(%arg4) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<16xf32>, f32)
    %50:2 = "nvvm.tcgen05.ld.red"(%arg4) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<32xf32>, f32)
    %51:2 = "nvvm.tcgen05.ld.red"(%arg4) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<64xf32>, f32)
    %52:2 = "nvvm.tcgen05.ld.red"(%arg4) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2_min", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr<6>):
    %31 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %32:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<2xi32>, i32)
    %33:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<4xi32>, i32)
    %34:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<8xi32>, i32)
    %35:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<16xi32>, i32)
    %36:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<32xi32>, i32)
    %37:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<64xi32>, i32)
    %38:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<128xi32>, i32)
    %39:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<2xf32>, f32)
    %40:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<4xf32>, f32)
    %41:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<8xf32>, f32)
    %42:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<16xf32>, f32)
    %43:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<32xf32>, f32)
    %44:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<64xf32>, f32)
    %45:2 = "nvvm.tcgen05.ld.red"(%arg3, %31) <{op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2_max", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<6>):
    %16 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %17:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<2xi32>, i32)
    %18:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<4xi32>, i32)
    %19:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<8xi32>, i32)
    %20:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<16xi32>, i32)
    %21:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<32xi32>, i32)
    %22:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<64xi32>, i32)
    %23:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<128xi32>, i32)
    %24:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<2xf32>, f32)
    %25:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<4xf32>, f32)
    %26:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<8xf32>, f32)
    %27:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<16xf32>, f32)
    %28:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<32xf32>, f32)
    %29:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<64xf32>, f32)
    %30:2 = "nvvm.tcgen05.ld.red"(%arg2, %16) <{op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2_min_nan_abs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr<6>):
    %8 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %9:2 = "nvvm.tcgen05.ld.red"(%arg1, %8) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<2xf32>, f32)
    %10:2 = "nvvm.tcgen05.ld.red"(%arg1, %8) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<4xf32>, f32)
    %11:2 = "nvvm.tcgen05.ld.red"(%arg1, %8) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<8xf32>, f32)
    %12:2 = "nvvm.tcgen05.ld.red"(%arg1, %8) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<16xf32>, f32)
    %13:2 = "nvvm.tcgen05.ld.red"(%arg1, %8) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<32xf32>, f32)
    %14:2 = "nvvm.tcgen05.ld.red"(%arg1, %8) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<64xf32>, f32)
    %15:2 = "nvvm.tcgen05.ld.red"(%arg1, %8) <{abs, nan, op = #nvvm<reduction_kind min>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2_max_nan_abs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %1:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<2xf32>, f32)
    %2:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<4xf32>, f32)
    %3:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<8xf32>, f32)
    %4:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<16xf32>, f32)
    %5:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<32xf32>, f32)
    %6:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<64xf32>, f32)
    %7:2 = "nvvm.tcgen05.ld.red"(%arg0, %0) <{abs, nan, op = #nvvm<reduction_kind max>, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> (vector<128xf32>, f32)
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_22 {
            input: r#"llvm.func @nvvm_tcgen05_mma_mxf8f6f4_block_scale_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>) {

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_mxf8f6f4_block_scale_cta_2(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>) {

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_mxf4_block_scale_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>) {

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_mxf4_block_scale_cta_2(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>) {

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_mxf4nvf4_block_scale_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>) {

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_1>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}

llvm.func @nvvm_tcgen05_mma_mxf4nvf4_block_scale_cta_2(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %scale_a: !llvm.ptr<6>, %scale_b : !llvm.ptr<6>) {

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, blockScale = #nvvm.tcgen05_mma_block_scale<block16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  nvvm.tcgen05.mma.block_scale %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %scale_a, %scale_b
  {kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>, ctaGroup = #nvvm.cta_group<cta_2>, blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_mma_mxf8f6f4_block_scale_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_mxf8f6f4_block_scale_cta_2(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_mxf4_block_scale_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_mxf4_block_scale_cta_2(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_mxf4nvf4_block_scale_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_mxf4nvf4_block_scale_cta_2(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>) {
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    nvvm.tcgen05.mma.block_scale %arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7 {blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_mxf8f6f4_block_scale_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg40: !llvm.ptr<6>, %arg41: i64, %arg42: i64, %arg43: i64, %arg44: i32, %arg45: i1, %arg46: !llvm.ptr<6>, %arg47: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg40, %arg41, %arg43, %arg44, %arg45, %arg46, %arg47) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_mxf8f6f4_block_scale_cta_2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg32: !llvm.ptr<6>, %arg33: i64, %arg34: i64, %arg35: i64, %arg36: i32, %arg37: i1, %arg38: !llvm.ptr<6>, %arg39: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg32, %arg33, %arg35, %arg36, %arg37, %arg38, %arg39) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf8f6f4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_mxf4_block_scale_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: !llvm.ptr<6>, %arg25: i64, %arg26: i64, %arg27: i64, %arg28: i32, %arg29: i1, %arg30: !llvm.ptr<6>, %arg31: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg24, %arg25, %arg27, %arg28, %arg29, %arg30, %arg31) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_mxf4_block_scale_cta_2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: !llvm.ptr<6>, %arg17: i64, %arg18: i64, %arg19: i64, %arg20: i32, %arg21: i1, %arg22: !llvm.ptr<6>, %arg23: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<default>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg16, %arg17, %arg19, %arg20, %arg21, %arg22, %arg23) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_mxf4nvf4_block_scale_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr<6>, %arg9: i64, %arg10: i64, %arg11: i64, %arg12: i32, %arg13: i1, %arg14: !llvm.ptr<6>, %arg15: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg8, %arg9, %arg11, %arg12, %arg13, %arg14, %arg15) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_mxf4nvf4_block_scale_cta_2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>, %arg7: !llvm.ptr<6>):
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block16>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "nvvm.tcgen05.mma.block_scale"(%arg0, %arg1, %arg3, %arg4, %arg5, %arg6, %arg7) <{blockScale = #nvvm.tcgen05_mma_block_scale<block32>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_2>, kind = #nvvm.tcgen05_mma_kind<mxf4nvf4>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, !llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_23 {
            input: r#"llvm.func @nvvm_exit() {
  nvvm.exit
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_exit() {
    nvvm.exit
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_exit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.exit"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_24 {
            input: r#"llvm.func @nvvm_breakpoint() {
  nvvm.breakpoint
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_breakpoint() {
    nvvm.breakpoint
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_breakpoint", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.breakpoint"() : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_25 {
            input: r#"llvm.func @nanosleep(%duration: i32) {
  nvvm.nanosleep %duration
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nanosleep(%arg0: i32) {
    nvvm.nanosleep %arg0
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "nanosleep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "nvvm.nanosleep"(%arg0) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_26 {
            input: r#"func.func @set_max_register() {
  nvvm.setmaxregister increase 232

  nvvm.setmaxregister decrease 40
  func.return
}
"#,
            custom: r#"module {
  func.func @set_max_register() {
    nvvm.setmaxregister increase 232
    nvvm.setmaxregister decrease 40
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "set_max_register"}> ({
    "nvvm.setmaxregister"() <{action = #nvvm<action increase>, regCount = 232 : i32}> : () -> ()
    "nvvm.setmaxregister"() <{action = #nvvm<action decrease>, regCount = 40 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_27 {
            input: r#"llvm.func @subf_canonicalize(%arg0 : f32, %arg1 : f32) -> f32 {
  %0 = nvvm.subf %arg0, %arg1 : f32
  llvm.return %0 : f32
}
"#,
            custom: r#"module {
  llvm.func @subf_canonicalize(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.subf %arg0, %arg1 : f32
    llvm.return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "subf_canonicalize", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.subf"(%arg0, %arg1) <{ftz = false, rnd = #nvvm.fp_rnd_mode<none>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    "llvm.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_28 {
            input: r#"llvm.func @inline_ptx_preserves_special_register() -> i32 {
  %0 = nvvm.inline_ptx "mov.u32 {$w0}, %laneid;" -> i32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  llvm.func @inline_ptx_preserves_special_register() -> i32 {
    %0 = nvvm.inline_ptx "mov.u32 {$w0}, %laneid;" -> i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "inline_ptx_preserves_special_register", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "nvvm.inline_ptx"() <{operandSegmentSizes = array<i32: 0, 0, 0>, ptxCode = "mov.u32 {$w0}, %laneid;"}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_29 {
            input: r#"llvm.func @nvvm_pmevent_mask() {
  nvvm.pmevent mask = 15000
  nvvm.pmevent mask = 4
  llvm.return
}

llvm.func @nvvm_pmevent_id() {
  nvvm.pmevent id = 10
  nvvm.pmevent id = 4
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_pmevent_mask() {
    nvvm.pmevent mask = 15000
    nvvm.pmevent mask = 4
    llvm.return
  }
  llvm.func @nvvm_pmevent_id() {
    nvvm.pmevent id = 10
    nvvm.pmevent id = 4
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_pmevent_mask", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.pmevent"() <{maskedEventId = 15000 : i16}> : () -> ()
    "nvvm.pmevent"() <{maskedEventId = 4 : i16}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_pmevent_id", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.pmevent"() <{eventId = 10 : i32}> : () -> ()
    "nvvm.pmevent"() <{eventId = 4 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_30 {
            input: r#"llvm.func @llvm_nvvm_tcgen05_shift(%taddr : !llvm.ptr<6>) {
  nvvm.tcgen05.shift %taddr : !llvm.ptr<6>

  nvvm.tcgen05.shift %taddr {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<6>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_tcgen05_shift(%arg0: !llvm.ptr<6>) {
    nvvm.tcgen05.shift %arg0 : !llvm.ptr<6>
    nvvm.tcgen05.shift %arg0 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<6>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_shift", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    "nvvm.tcgen05.shift"(%arg0) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<6>) -> ()
    "nvvm.tcgen05.shift"(%arg0) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<6>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_31 {
            input: r#"llvm.func @memorybarrier() {
  nvvm.memory.barrier #nvvm.mem_scope<cta>
  nvvm.memory.barrier #nvvm.mem_scope<cluster>
  nvvm.memory.barrier #nvvm.mem_scope<gpu>
  nvvm.memory.barrier #nvvm.mem_scope<sys>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @memorybarrier() {
    nvvm.memory.barrier <cta>
    nvvm.memory.barrier <cluster>
    nvvm.memory.barrier <gpu>
    nvvm.memory.barrier <sys>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "memorybarrier", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<cta>}> : () -> ()
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<cluster>}> : () -> ()
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<gpu>}> : () -> ()
    "nvvm.memory.barrier"() <{scope = #nvvm.mem_scope<sys>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_32 {
            input: r#"llvm.func @convert_f4x2_to_f16x2(%src : i8) {
  %res1 = nvvm.convert.f4x2.to.f16x2 %src : i8 (f4E2M1FN)-> vector<2xf16>
  %res2 = nvvm.convert.f4x2.to.f16x2 %src {relu = true} : i8 (f4E2M1FN)-> vector<2xf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f4x2_to_f16x2(%arg0: i8) {
    %0 = nvvm.convert.f4x2.to.f16x2 %arg0 : i8(f4E2M1FN) -> vector<2xf16>
    %1 = nvvm.convert.f4x2.to.f16x2 %arg0 {relu = true} : i8(f4E2M1FN) -> vector<2xf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i8)>, linkage = #llvm.linkage<external>, sym_name = "convert_f4x2_to_f16x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i8):
    %0 = "nvvm.convert.f4x2.to.f16x2"(%arg0) <{relu = false, srcType = f4E2M1FN}> : (i8) -> vector<2xf16>
    %1 = "nvvm.convert.f4x2.to.f16x2"(%arg0) <{relu = true, srcType = f4E2M1FN}> : (i8) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_33 {
            input: r#"llvm.func @convert_f32x2_to_f4x2_e2m1(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f4x2 %srcA, %srcB : i8 (f4E2M1FN)
  %res2 = nvvm.convert.f32x2.to.f4x2 %srcA, %srcB {relu = true} : i8 (f4E2M1FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x2_to_f4x2_e2m1(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f4x2 %arg0, %arg1 : i8(f4E2M1FN)
    %1 = nvvm.convert.f32x2.to.f4x2 %arg0, %arg1 {relu = true} : i8(f4E2M1FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_f4x2_e2m1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.convert.f32x2.to.f4x2"(%arg0, %arg1) <{dstTy = f4E2M1FN, relu = false}> : (f32, f32) -> i8
    %1 = "nvvm.convert.f32x2.to.f4x2"(%arg0, %arg1) <{dstTy = f4E2M1FN, relu = true}> : (f32, f32) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_34 {
            input: r#"llvm.func @convert_f16x2_to_f4x2(%srcA : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f4x2 %srcA : vector<2xf16> -> i8 (f4E2M1FN)
  %res2 = nvvm.convert.f16x2.to.f4x2 %srcA {relu = true} : vector<2xf16> -> i8 (f4E2M1FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f16x2_to_f4x2(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f4x2 %arg0 : vector<2xf16> -> i8(f4E2M1FN)
    %1 = nvvm.convert.f16x2.to.f4x2 %arg0 {relu = true} : vector<2xf16> -> i8(f4E2M1FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_f4x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>):
    %0 = "nvvm.convert.f16x2.to.f4x2"(%arg0) <{dstTy = f4E2M1FN, relu = false}> : (vector<2xf16>) -> i8
    %1 = "nvvm.convert.f16x2.to.f4x2"(%arg0) <{dstTy = f4E2M1FN, relu = true}> : (vector<2xf16>) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_35 {
            input: r#"llvm.func @convert_bf16x2_to_f4x2(%srcA : vector<2xbf16>) {
  %res1 = nvvm.convert.bf16x2.to.f4x2 %srcA : vector<2xbf16> -> i8 (f4E2M1FN)
  %res2 = nvvm.convert.bf16x2.to.f4x2 %srcA {relu = true} : vector<2xbf16> -> i8 (f4E2M1FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_bf16x2_to_f4x2(%arg0: vector<2xbf16>) {
    %0 = nvvm.convert.bf16x2.to.f4x2 %arg0 : vector<2xbf16> -> i8(f4E2M1FN)
    %1 = nvvm.convert.bf16x2.to.f4x2 %arg0 {relu = true} : vector<2xbf16> -> i8(f4E2M1FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_f4x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xbf16>):
    %0 = "nvvm.convert.bf16x2.to.f4x2"(%arg0) <{dstTy = f4E2M1FN, relu = false}> : (vector<2xbf16>) -> i8
    %1 = "nvvm.convert.bf16x2.to.f4x2"(%arg0) <{dstTy = f4E2M1FN, relu = true}> : (vector<2xbf16>) -> i8
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_36 {
            input: r#"// f32 rsqrt -- non-ftz and ftz forms.
llvm.func @rsqrt_f32(%a : f32) -> f32 {
  %r1 = nvvm.rsqrt %a : f32
  %r2 = nvvm.rsqrt %r1 {ftz = true} : f32
  llvm.return %r2 : f32
}

// f64 rsqrt -- non-ftz and ftz forms.
llvm.func @rsqrt_f64(%a : f64) -> f64 {
  %r1 = nvvm.rsqrt %a : f64
  %r2 = nvvm.rsqrt %r1 {ftz = true} : f64
  llvm.return %r2 : f64
}
"#,
            custom: r#"module {
  llvm.func @rsqrt_f32(%arg0: f32) -> f32 {
    %0 = nvvm.rsqrt %arg0 : f32
    %1 = nvvm.rsqrt %0 {ftz = true} : f32
    llvm.return %1 : f32
  }
  llvm.func @rsqrt_f64(%arg0: f64) -> f64 {
    %0 = nvvm.rsqrt %arg0 : f64
    %1 = nvvm.rsqrt %0 {ftz = true} : f64
    llvm.return %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "rsqrt_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f32):
    %2 = "nvvm.rsqrt"(%arg1) <{ftz = false}> : (f32) -> f32
    %3 = "nvvm.rsqrt"(%2) <{ftz = true}> : (f32) -> f32
    "llvm.return"(%3) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64)>, linkage = #llvm.linkage<external>, sym_name = "rsqrt_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64):
    %0 = "nvvm.rsqrt"(%arg0) <{ftz = false}> : (f64) -> f64
    %1 = "nvvm.rsqrt"(%0) <{ftz = true}> : (f64) -> f64
    "llvm.return"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_37 {
            input: r#"// Test F32x4 -> F4x4 (E2M1) with stochastic rounding (.rs)

llvm.func @convert_f32x4_to_f4x4_e2m1_rs(%src : vector<4xf32>, %rbits : i32) -> i16 {
  %res = nvvm.convert.f32x4.to.f4x4 %src, %rbits : vector<4xf32> -> i16 (f4E2M1FN)
  llvm.return %res : i16
}

llvm.func @convert_f32x4_to_f4x4_e2m1_rs_relu(%src : vector<4xf32>, %rbits : i32) -> i16 {
  %res = nvvm.convert.f32x4.to.f4x4 %src, %rbits {relu = true} : vector<4xf32> -> i16 (f4E2M1FN)
  llvm.return %res : i16
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x4_to_f4x4_e2m1_rs(%arg0: vector<4xf32>, %arg1: i32) -> i16 {
    %0 = nvvm.convert.f32x4.to.f4x4 %arg0, %arg1 : vector<4xf32> -> i16(f4E2M1FN)
    llvm.return %0 : i16
  }
  llvm.func @convert_f32x4_to_f4x4_e2m1_rs_relu(%arg0: vector<4xf32>, %arg1: i32) -> i16 {
    %0 = nvvm.convert.f32x4.to.f4x4 %arg0, %arg1 {relu = true} : vector<4xf32> -> i16(f4E2M1FN)
    llvm.return %0 : i16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i16 (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f4x4_e2m1_rs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<4xf32>, %arg3: i32):
    %1 = "nvvm.convert.f32x4.to.f4x4"(%arg2, %arg3) <{dstTy = f4E2M1FN, relu = false}> : (vector<4xf32>, i32) -> i16
    "llvm.return"(%1) : (i16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i16 (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f4x4_e2m1_rs_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: i32):
    %0 = "nvvm.convert.f32x4.to.f4x4"(%arg0, %arg1) <{dstTy = f4E2M1FN, relu = true}> : (vector<4xf32>, i32) -> i16
    "llvm.return"(%0) : (i16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_38 {
            input: r#"llvm.func @convert_f8x2_to_f16x2_e4m3(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f8x2.to.f16x2 %src : vector<2xi8> (f8E4M3FN)-> vector<2xf16>
  %res2 = nvvm.convert.f8x2.to.f16x2 %src {relu = true} : vector<2xi8> (f8E4M3FN)-> vector<2xf16>
  llvm.return
}

llvm.func @convert_f8x2_to_f16x2_e5m2(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f8x2.to.f16x2 %src : vector<2xi8> (f8E5M2)-> vector<2xf16>
  %res2 = nvvm.convert.f8x2.to.f16x2 %src {relu = true} : vector<2xi8> (f8E5M2)-> vector<2xf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f8x2_to_f16x2_e4m3(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f8x2.to.f16x2 %arg0 : vector<2xi8>(f8E4M3FN) -> vector<2xf16>
    %1 = nvvm.convert.f8x2.to.f16x2 %arg0 {relu = true} : vector<2xi8>(f8E4M3FN) -> vector<2xf16>
    llvm.return
  }
  llvm.func @convert_f8x2_to_f16x2_e5m2(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f8x2.to.f16x2 %arg0 : vector<2xi8>(f8E5M2) -> vector<2xf16>
    %1 = nvvm.convert.f8x2.to.f16x2 %arg0 {relu = true} : vector<2xi8>(f8E5M2) -> vector<2xf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_f16x2_e4m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: vector<2xi8>):
    %2 = "nvvm.convert.f8x2.to.f16x2"(%arg1) <{relu = false, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xf16>
    %3 = "nvvm.convert.f8x2.to.f16x2"(%arg1) <{relu = true, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_f16x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>):
    %0 = "nvvm.convert.f8x2.to.f16x2"(%arg0) <{relu = false, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xf16>
    %1 = "nvvm.convert.f8x2.to.f16x2"(%arg0) <{relu = true, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_39 {
            input: r#"llvm.func @convert_f6x2_to_f16x2_e2m3(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f6x2.to.f16x2 %src : vector<2xi8> (f6E2M3FN)-> vector<2xf16>
  %res2 = nvvm.convert.f6x2.to.f16x2 %src {relu = true} : vector<2xi8> (f6E2M3FN)-> vector<2xf16>
  llvm.return
}

llvm.func @convert_f6x2_to_f16x2_e3m2(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f6x2.to.f16x2 %src : vector<2xi8> (f6E3M2FN)-> vector<2xf16>
  %res2 = nvvm.convert.f6x2.to.f16x2 %src {relu = true} : vector<2xi8> (f6E3M2FN)-> vector<2xf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f6x2_to_f16x2_e2m3(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f6x2.to.f16x2 %arg0 : vector<2xi8>(f6E2M3FN) -> vector<2xf16>
    %1 = nvvm.convert.f6x2.to.f16x2 %arg0 {relu = true} : vector<2xi8>(f6E2M3FN) -> vector<2xf16>
    llvm.return
  }
  llvm.func @convert_f6x2_to_f16x2_e3m2(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f6x2.to.f16x2 %arg0 : vector<2xi8>(f6E3M2FN) -> vector<2xf16>
    %1 = nvvm.convert.f6x2.to.f16x2 %arg0 {relu = true} : vector<2xi8>(f6E3M2FN) -> vector<2xf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f6x2_to_f16x2_e2m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: vector<2xi8>):
    %2 = "nvvm.convert.f6x2.to.f16x2"(%arg1) <{relu = false, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xf16>
    %3 = "nvvm.convert.f6x2.to.f16x2"(%arg1) <{relu = true, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f6x2_to_f16x2_e3m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>):
    %0 = "nvvm.convert.f6x2.to.f16x2"(%arg0) <{relu = false, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xf16>
    %1 = "nvvm.convert.f6x2.to.f16x2"(%arg0) <{relu = true, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_40 {
            input: r#"// Test F32x4 -> F8x4 (E5M2) with stochastic rounding (.rs)

llvm.func @convert_f32x4_to_f8x4_e5m2_rs(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f8x4 %src, %rbits : vector<4xf32> -> vector<4xi8> (f8E5M2)
  llvm.return %res : vector<4xi8>
}

llvm.func @convert_f32x4_to_f8x4_e5m2_rs_relu(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f8x4 %src, %rbits {relu = true} : vector<4xf32> -> vector<4xi8> (f8E5M2)
  llvm.return %res : vector<4xi8>
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x4_to_f8x4_e5m2_rs(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f8x4 %arg0, %arg1 : vector<4xf32> -> vector<4xi8>(f8E5M2)
    llvm.return %0 : vector<4xi8>
  }
  llvm.func @convert_f32x4_to_f8x4_e5m2_rs_relu(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f8x4 %arg0, %arg1 {relu = true} : vector<4xf32> -> vector<4xi8>(f8E5M2)
    llvm.return %0 : vector<4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f8x4_e5m2_rs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<4xf32>, %arg3: i32):
    %1 = "nvvm.convert.f32x4.to.f8x4"(%arg2, %arg3) <{dstTy = f8E5M2, relu = false}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%1) : (vector<4xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f8x4_e5m2_rs_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: i32):
    %0 = "nvvm.convert.f32x4.to.f8x4"(%arg0, %arg1) <{dstTy = f8E5M2, relu = true}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%0) : (vector<4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_41 {
            input: r#"// Test F32x4 -> F6x4 (E2M3) with stochastic rounding (.rs)

llvm.func @convert_f32x4_to_f6x4_e2m3_rs(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f6x4 %src, %rbits : vector<4xf32> -> vector<4xi8> (f6E2M3FN)
  llvm.return %res : vector<4xi8>
}

llvm.func @convert_f32x4_to_f6x4_e2m3_rs_relu(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
  %res = nvvm.convert.f32x4.to.f6x4 %src, %rbits {relu = true} : vector<4xf32> -> vector<4xi8> (f6E2M3FN)
  llvm.return %res : vector<4xi8>
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x4_to_f6x4_e2m3_rs(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f6x4 %arg0, %arg1 : vector<4xf32> -> vector<4xi8>(f6E2M3FN)
    llvm.return %0 : vector<4xi8>
  }
  llvm.func @convert_f32x4_to_f6x4_e2m3_rs_relu(%arg0: vector<4xf32>, %arg1: i32) -> vector<4xi8> {
    %0 = nvvm.convert.f32x4.to.f6x4 %arg0, %arg1 {relu = true} : vector<4xf32> -> vector<4xi8>(f6E2M3FN)
    llvm.return %0 : vector<4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f6x4_e2m3_rs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<4xf32>, %arg3: i32):
    %1 = "nvvm.convert.f32x4.to.f6x4"(%arg2, %arg3) <{dstTy = f6E2M3FN, relu = false}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%1) : (vector<4xi8>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<4xi8> (vector<4xf32>, i32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x4_to_f6x4_e2m3_rs_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: i32):
    %0 = "nvvm.convert.f32x4.to.f6x4"(%arg0, %arg1) <{dstTy = f6E2M3FN, relu = true}> : (vector<4xf32>, i32) -> vector<4xi8>
    "llvm.return"(%0) : (vector<4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_42 {
            input: r#"llvm.func @convert_f4x2_to_bf16x2(%src : i8, %scale_factor : i16) {
  %res1 = nvvm.convert.f4x2.to.bf16x2 %src : i8 (f4E2M1FN) -> vector<2xbf16>
  %res2 = nvvm.convert.f4x2.to.bf16x2 %src {relu = true} : i8 (f4E2M1FN) -> vector<2xbf16>
  %res3 = nvvm.convert.f4x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : i8 (f4E2M1FN) -> vector<2xbf16>
  %res4 = nvvm.convert.f4x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : i8 (f4E2M1FN) -> vector<2xbf16>
  %res5 = nvvm.convert.f4x2.to.bf16x2 %src, %scale_factor : i8 (f4E2M1FN) -> vector<2xbf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f4x2_to_bf16x2(%arg0: i8, %arg1: i16) {
    %0 = nvvm.convert.f4x2.to.bf16x2 %arg0 : i8(f4E2M1FN) -> vector<2xbf16>
    %1 = nvvm.convert.f4x2.to.bf16x2 %arg0 {relu = true} : i8(f4E2M1FN) -> vector<2xbf16>
    %2 = nvvm.convert.f4x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : i8(f4E2M1FN) -> vector<2xbf16>
    %3 = nvvm.convert.f4x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : i8(f4E2M1FN) -> vector<2xbf16>
    %4 = nvvm.convert.f4x2.to.bf16x2 %arg0, %arg1 : i8(f4E2M1FN) -> vector<2xbf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i8, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f4x2_to_bf16x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i8, %arg1: i16):
    %0 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %1 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %2 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %3 = "nvvm.convert.f4x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f4E2M1FN}> : (i8) -> vector<2xbf16>
    %4 = "nvvm.convert.f4x2.to.bf16x2"(%arg0, %arg1) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f4E2M1FN}> : (i8, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_43 {
            input: r#"llvm.func @convert_f32x2_to_fp6x2_e2m3(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f6x2 %srcA, %srcB : i16 (f6E2M3FN)
  %res2 = nvvm.convert.f32x2.to.f6x2 %srcA, %srcB {relu = true} : i16 (f6E2M3FN)
  llvm.return
}

llvm.func @convert_f32x2_to_fp6x2_e3m2(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f6x2 %srcA, %srcB : i16 (f6E3M2FN)
  %res2 = nvvm.convert.f32x2.to.f6x2 %srcA, %srcB {relu = true} : i16 (f6E3M2FN)
  llvm.return
}

llvm.func @convert_f32x2_to_fp6x2_vector(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f6x2 %srcA, %srcB : vector<2xi8> (f6E2M3FN)
  %res2 = nvvm.convert.f32x2.to.f6x2 %srcA, %srcB : vector<2xi8> (f6E3M2FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x2_to_fp6x2_e2m3(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f6x2 %arg0, %arg1 : i16(f6E2M3FN)
    %1 = nvvm.convert.f32x2.to.f6x2 %arg0, %arg1 {relu = true} : i16(f6E2M3FN)
    llvm.return
  }
  llvm.func @convert_f32x2_to_fp6x2_e3m2(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f6x2 %arg0, %arg1 : i16(f6E3M2FN)
    %1 = nvvm.convert.f32x2.to.f6x2 %arg0, %arg1 {relu = true} : i16(f6E3M2FN)
    llvm.return
  }
  llvm.func @convert_f32x2_to_fp6x2_vector(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f6x2 %arg0, %arg1 : vector<2xi8>(f6E2M3FN)
    %1 = nvvm.convert.f32x2.to.f6x2 %arg0, %arg1 : vector<2xi8>(f6E3M2FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_fp6x2_e2m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f32, %arg5: f32):
    %4 = "nvvm.convert.f32x2.to.f6x2"(%arg4, %arg5) <{dstTy = f6E2M3FN, relu = false}> : (f32, f32) -> i16
    %5 = "nvvm.convert.f32x2.to.f6x2"(%arg4, %arg5) <{dstTy = f6E2M3FN, relu = true}> : (f32, f32) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_fp6x2_e3m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %2 = "nvvm.convert.f32x2.to.f6x2"(%arg2, %arg3) <{dstTy = f6E3M2FN, relu = false}> : (f32, f32) -> i16
    %3 = "nvvm.convert.f32x2.to.f6x2"(%arg2, %arg3) <{dstTy = f6E3M2FN, relu = true}> : (f32, f32) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_fp6x2_vector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.convert.f32x2.to.f6x2"(%arg0, %arg1) <{dstTy = f6E2M3FN, relu = false}> : (f32, f32) -> vector<2xi8>
    %1 = "nvvm.convert.f32x2.to.f6x2"(%arg0, %arg1) <{dstTy = f6E3M2FN, relu = false}> : (f32, f32) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_44 {
            input: r#"llvm.func @mbarrier_expect_tx_shared(%barrier: !llvm.ptr<3>, %tx_count : i32) {
  nvvm.mbarrier.expect_tx %barrier, %tx_count : !llvm.ptr<3>, i32
  nvvm.mbarrier.expect_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<3>, i32
  nvvm.mbarrier.expect_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32

  llvm.return
}

llvm.func @mbarrier_expect_tx_shared_cluster(%barrier: !llvm.ptr<7>, %tx_count : i32) {
  nvvm.mbarrier.expect_tx %barrier, %tx_count : !llvm.ptr<7>, i32
  nvvm.mbarrier.expect_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<7>, i32
  nvvm.mbarrier.expect_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_expect_tx_shared(%arg0: !llvm.ptr<3>, %arg1: i32) {
    nvvm.mbarrier.expect_tx %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.mbarrier.expect_tx %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.mbarrier.expect_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32
    llvm.return
  }
  llvm.func @mbarrier_expect_tx_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: i32) {
    nvvm.mbarrier.expect_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.expect_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.expect_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_expect_tx_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>, %arg3: i32):
    "nvvm.mbarrier.expect_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.mbarrier.expect_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.mbarrier.expect_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_expect_tx_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<7>, %arg1: i32):
    "nvvm.mbarrier.expect_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.expect_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.expect_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_45 {
            input: r#"llvm.func @convert_f16x2_to_f8x2_e4m3(%src : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> i16 (f8E4M3FN)
  %res2 = nvvm.convert.f16x2.to.f8x2 %src {relu = true} : vector<2xf16> -> i16 (f8E4M3FN)
  llvm.return
}

llvm.func @convert_f16x2_to_f8x2_e5m2(%src : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> i16 (f8E5M2)
  %res2 = nvvm.convert.f16x2.to.f8x2 %src {relu = true} : vector<2xf16> -> i16 (f8E5M2)
  llvm.return
}

llvm.func @convert_f16x2_to_f8x2_vector_return(%src : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> vector<2xi8> (f8E4M3FN)
  %res2 = nvvm.convert.f16x2.to.f8x2 %src : vector<2xf16> -> vector<2xi8> (f8E5M2)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f16x2_to_f8x2_e4m3(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> i16(f8E4M3FN)
    %1 = nvvm.convert.f16x2.to.f8x2 %arg0 {relu = true} : vector<2xf16> -> i16(f8E4M3FN)
    llvm.return
  }
  llvm.func @convert_f16x2_to_f8x2_e5m2(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> i16(f8E5M2)
    %1 = nvvm.convert.f16x2.to.f8x2 %arg0 {relu = true} : vector<2xf16> -> i16(f8E5M2)
    llvm.return
  }
  llvm.func @convert_f16x2_to_f8x2_vector_return(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> vector<2xi8>(f8E4M3FN)
    %1 = nvvm.convert.f16x2.to.f8x2 %arg0 : vector<2xf16> -> vector<2xi8>(f8E5M2)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_f8x2_e4m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xf16>):
    %4 = "nvvm.convert.f16x2.to.f8x2"(%arg2) <{dstTy = f8E4M3FN, relu = false}> : (vector<2xf16>) -> i16
    %5 = "nvvm.convert.f16x2.to.f8x2"(%arg2) <{dstTy = f8E4M3FN, relu = true}> : (vector<2xf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_f8x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: vector<2xf16>):
    %2 = "nvvm.convert.f16x2.to.f8x2"(%arg1) <{dstTy = f8E5M2, relu = false}> : (vector<2xf16>) -> i16
    %3 = "nvvm.convert.f16x2.to.f8x2"(%arg1) <{dstTy = f8E5M2, relu = true}> : (vector<2xf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_f8x2_vector_return", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>):
    %0 = "nvvm.convert.f16x2.to.f8x2"(%arg0) <{dstTy = f8E4M3FN, relu = false}> : (vector<2xf16>) -> vector<2xi8>
    %1 = "nvvm.convert.f16x2.to.f8x2"(%arg0) <{dstTy = f8E5M2, relu = false}> : (vector<2xf16>) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_46 {
            input: r#"llvm.func @mbarrier_complete_tx_shared(%barrier: !llvm.ptr<3>, %tx_count : i32) {
  nvvm.mbarrier.complete_tx %barrier, %tx_count : !llvm.ptr<3>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<3>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32

  llvm.return
}

llvm.func @mbarrier_complete_tx_shared_cluster(%barrier: !llvm.ptr<7>, %tx_count : i32) {
  nvvm.mbarrier.complete_tx %barrier, %tx_count : !llvm.ptr<7>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cta>} : !llvm.ptr<7>, i32
  nvvm.mbarrier.complete_tx %barrier, %tx_count {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_complete_tx_shared(%arg0: !llvm.ptr<3>, %arg1: i32) {
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32
    llvm.return
  }
  llvm.func @mbarrier_complete_tx_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: i32) {
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 : !llvm.ptr<7>, i32
    nvvm.mbarrier.complete_tx %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<7>, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_complete_tx_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>, %arg3: i32):
    "nvvm.mbarrier.complete_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg2, %arg3) <{scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_complete_tx_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<7>, %arg1: i32):
    "nvvm.mbarrier.complete_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<7>, i32) -> ()
    "nvvm.mbarrier.complete_tx"(%arg0, %arg1) <{scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<7>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_47 {
            input: r#"llvm.func @convert_f16x2_to_fp6x2_e2m3(%srcA : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f6x2 %srcA : vector<2xf16> -> i16 (f6E2M3FN)
  %res2 = nvvm.convert.f16x2.to.f6x2 %srcA {relu = true} : vector<2xf16> -> i16 (f6E2M3FN)
  llvm.return
}

llvm.func @convert_f16x2_to_fp6x2_e3m2(%srcA : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f6x2 %srcA : vector<2xf16> -> i16 (f6E3M2FN)
  %res2 = nvvm.convert.f16x2.to.f6x2 %srcA {relu = true} : vector<2xf16> -> i16 (f6E3M2FN)
  llvm.return
}

llvm.func @convert_f16x2_to_fp6x2_vector(%srcA : vector<2xf16>) {
  %res1 = nvvm.convert.f16x2.to.f6x2 %srcA : vector<2xf16> -> vector<2xi8> (f6E2M3FN)
  %res2 = nvvm.convert.f16x2.to.f6x2 %srcA : vector<2xf16> -> vector<2xi8> (f6E3M2FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f16x2_to_fp6x2_e2m3(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f6x2 %arg0 : vector<2xf16> -> i16(f6E2M3FN)
    %1 = nvvm.convert.f16x2.to.f6x2 %arg0 {relu = true} : vector<2xf16> -> i16(f6E2M3FN)
    llvm.return
  }
  llvm.func @convert_f16x2_to_fp6x2_e3m2(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f6x2 %arg0 : vector<2xf16> -> i16(f6E3M2FN)
    %1 = nvvm.convert.f16x2.to.f6x2 %arg0 {relu = true} : vector<2xf16> -> i16(f6E3M2FN)
    llvm.return
  }
  llvm.func @convert_f16x2_to_fp6x2_vector(%arg0: vector<2xf16>) {
    %0 = nvvm.convert.f16x2.to.f6x2 %arg0 : vector<2xf16> -> vector<2xi8>(f6E2M3FN)
    %1 = nvvm.convert.f16x2.to.f6x2 %arg0 : vector<2xf16> -> vector<2xi8>(f6E3M2FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_fp6x2_e2m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xf16>):
    %4 = "nvvm.convert.f16x2.to.f6x2"(%arg2) <{dstTy = f6E2M3FN, relu = false}> : (vector<2xf16>) -> i16
    %5 = "nvvm.convert.f16x2.to.f6x2"(%arg2) <{dstTy = f6E2M3FN, relu = true}> : (vector<2xf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_fp6x2_e3m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: vector<2xf16>):
    %2 = "nvvm.convert.f16x2.to.f6x2"(%arg1) <{dstTy = f6E3M2FN, relu = false}> : (vector<2xf16>) -> i16
    %3 = "nvvm.convert.f16x2.to.f6x2"(%arg1) <{dstTy = f6E3M2FN, relu = true}> : (vector<2xf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f16x2_to_fp6x2_vector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>):
    %0 = "nvvm.convert.f16x2.to.f6x2"(%arg0) <{dstTy = f6E2M3FN, relu = false}> : (vector<2xf16>) -> vector<2xi8>
    %1 = "nvvm.convert.f16x2.to.f6x2"(%arg0) <{dstTy = f6E3M2FN, relu = false}> : (vector<2xf16>) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_48 {
            input: r#"llvm.func @llvm_nvvm_tcgen05_commit_generic(%barrier : !llvm.ptr, %cta_mask : i16) {
  nvvm.tcgen05.commit %barrier : !llvm.ptr

  nvvm.tcgen05.commit %barrier {group = #nvvm.cta_group<cta_2>} : !llvm.ptr

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask : !llvm.ptr, i16

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i16
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_commit_shared(%barrier : !llvm.ptr<3>, %cta_mask : i16) {
  nvvm.tcgen05.commit %barrier : !llvm.ptr<3>

  nvvm.tcgen05.commit %barrier {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask : !llvm.ptr<3>, i16

  nvvm.tcgen05.commit %barrier, multicast_mask = %cta_mask {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i16
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_tcgen05_commit_generic(%arg0: !llvm.ptr, %arg1: i16) {
    nvvm.tcgen05.commit %arg0 : !llvm.ptr
    nvvm.tcgen05.commit %arg0 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 : !llvm.ptr, i16
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i16
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_commit_shared(%arg0: !llvm.ptr<3>, %arg1: i16) {
    nvvm.tcgen05.commit %arg0 : !llvm.ptr<3>
    nvvm.tcgen05.commit %arg0 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 : !llvm.ptr<3>, i16
    nvvm.tcgen05.commit %arg0, multicast_mask = %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i16
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i16)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_commit_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr, %arg3: i16):
    "nvvm.tcgen05.commit"(%arg2) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr) -> ()
    "nvvm.tcgen05.commit"(%arg2) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr) -> ()
    "nvvm.tcgen05.commit"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr, i16) -> ()
    "nvvm.tcgen05.commit"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr, i16) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i16)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_commit_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i16):
    "nvvm.tcgen05.commit"(%arg0) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<3>) -> ()
    "nvvm.tcgen05.commit"(%arg0) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<3>) -> ()
    "nvvm.tcgen05.commit"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<3>, i16) -> ()
    "nvvm.tcgen05.commit"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<3>, i16) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_49 {
            input: r#"llvm.func @convert_bf16x2_to_fp6x2_e2m3(%srcA : vector<2xbf16>, %scale_factor : i16) {
  %res1 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> i16 (f6E2M3FN)
  %res2 = nvvm.convert.bf16x2.to.f6x2 %srcA {relu = true} : vector<2xbf16> -> i16 (f6E2M3FN)
  llvm.return
}

llvm.func @convert_bf16x2_to_fp6x2_e3m2(%srcA : vector<2xbf16>, %scale_factor : i16) {
  %res1 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> i16 (f6E3M2FN)
  %res2 = nvvm.convert.bf16x2.to.f6x2 %srcA {relu = true} : vector<2xbf16> -> i16 (f6E3M2FN)
  llvm.return
}

llvm.func @convert_bf16x2_to_fp6x2_vector(%srcA : vector<2xbf16>, %scale_factor : i16) {
  %res1 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> vector<2xi8> (f6E2M3FN)
  %res2 = nvvm.convert.bf16x2.to.f6x2 %srcA : vector<2xbf16> -> vector<2xi8> (f6E3M2FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_bf16x2_to_fp6x2_e2m3(%arg0: vector<2xbf16>, %arg1: i16) {
    %0 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> i16(f6E2M3FN)
    %1 = nvvm.convert.bf16x2.to.f6x2 %arg0 {relu = true} : vector<2xbf16> -> i16(f6E2M3FN)
    llvm.return
  }
  llvm.func @convert_bf16x2_to_fp6x2_e3m2(%arg0: vector<2xbf16>, %arg1: i16) {
    %0 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> i16(f6E3M2FN)
    %1 = nvvm.convert.bf16x2.to.f6x2 %arg0 {relu = true} : vector<2xbf16> -> i16(f6E3M2FN)
    llvm.return
  }
  llvm.func @convert_bf16x2_to_fp6x2_vector(%arg0: vector<2xbf16>, %arg1: i16) {
    %0 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> vector<2xi8>(f6E2M3FN)
    %1 = nvvm.convert.bf16x2.to.f6x2 %arg0 : vector<2xbf16> -> vector<2xi8>(f6E3M2FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_fp6x2_e2m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: vector<2xbf16>, %arg5: i16):
    %4 = "nvvm.convert.bf16x2.to.f6x2"(%arg4) <{dstTy = f6E2M3FN, relu = false}> : (vector<2xbf16>) -> i16
    %5 = "nvvm.convert.bf16x2.to.f6x2"(%arg4) <{dstTy = f6E2M3FN, relu = true}> : (vector<2xbf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_fp6x2_e3m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xbf16>, %arg3: i16):
    %2 = "nvvm.convert.bf16x2.to.f6x2"(%arg2) <{dstTy = f6E3M2FN, relu = false}> : (vector<2xbf16>) -> i16
    %3 = "nvvm.convert.bf16x2.to.f6x2"(%arg2) <{dstTy = f6E3M2FN, relu = true}> : (vector<2xbf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_fp6x2_vector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xbf16>, %arg1: i16):
    %0 = "nvvm.convert.bf16x2.to.f6x2"(%arg0) <{dstTy = f6E2M3FN, relu = false}> : (vector<2xbf16>) -> vector<2xi8>
    %1 = "nvvm.convert.bf16x2.to.f6x2"(%arg0) <{dstTy = f6E3M2FN, relu = false}> : (vector<2xbf16>) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_50 {
            input: r#"!mat64f32 = !llvm.struct<(
  f32, f32, f32, f32, f32, f32, f32, f32, 
  f32, f32, f32, f32, f32, f32, f32, f32)>

func.func @wgmma_f32_f16_f16(%descA : i64, %descB : i64) -> !mat64f32{  
  %result = llvm.mlir.undef : !mat64f32
  %result1 = nvvm.wgmma.mma_async 
      %descA, %descB, %result,
      #nvvm.shape<m = 64, n = 32, k = 16>, 
      D [<f32>, #nvvm.wgmma_scale_out<zero>],
      A [<f16>, #nvvm.wgmma_scale_in<neg>, <col>], 
      B [<f16>, #nvvm.wgmma_scale_in<neg>, <col>]
      :!mat64f32 -> !mat64f32
  %c2 = arith.constant 2 : i64
  %descAnext = arith.addi %descA, %c2 : i64
  %descBnext = arith.addi %descB, %c2 : i64
  %result2 = nvvm.wgmma.mma_async 
      %descAnext, %descBnext, %result1,
      #nvvm.shape<m = 64, n = 32, k = 16>, 
      D [<f32>, #nvvm.wgmma_scale_out<zero>],
      A [<f16>, #nvvm.wgmma_scale_in<neg>, <col>], 
      B [<f16>, #nvvm.wgmma_scale_in<neg>, <col>]
      : !mat64f32 -> !mat64f32
  return %result2 : !mat64f32
}
"#,
            custom: r#"module {
  func.func @wgmma_f32_f16_f16(%arg0: i64, %arg1: i64) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)> {
    %0 = llvm.mlir.undef : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>
    %1 = nvvm.wgmma.mma_async %arg0, %arg1, %0, <m = 64, n = 32, k = 16>, D[<f32>, <zero>], A[<f16>, <neg>, <col>], B[<f16>, <neg>, <col>] : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)> -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>
    %c2_i64 = arith.constant 2 : i64
    %2 = arith.addi %arg0, %c2_i64 : i64
    %3 = arith.addi %arg1, %c2_i64 : i64
    %4 = nvvm.wgmma.mma_async %2, %3, %1, <m = 64, n = 32, k = 16>, D[<f32>, <zero>], A[<f16>, <neg>, <col>], B[<f16>, <neg>, <col>] : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)> -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>
    return %4 : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64, i64) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>, sym_name = "wgmma_f32_f16_f16"}> ({
  ^bb0(%arg0: i64, %arg1: i64):
    %0 = "llvm.mlir.undef"() : () -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>
    %1 = "nvvm.wgmma.mma_async"(%0, %arg0, %arg1) <{layoutA = #nvvm.mma_layout<col>, layoutB = #nvvm.mma_layout<col>, scaleA = #nvvm.wgmma_scale_in<neg>, scaleB = #nvvm.wgmma_scale_in<neg>, scaleD = #nvvm.wgmma_scale_out<zero>, shape = #nvvm.shape<m = 64, n = 32, k = 16>, typeA = #nvvm.wgmma_type<f16>, typeB = #nvvm.wgmma_type<f16>, typeD = #nvvm.wgmma_type<f32>}> : (!llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>, i64, i64) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>
    %2 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %3 = "arith.addi"(%arg0, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    %4 = "arith.addi"(%arg1, %2) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    %5 = "nvvm.wgmma.mma_async"(%1, %3, %4) <{layoutA = #nvvm.mma_layout<col>, layoutB = #nvvm.mma_layout<col>, scaleA = #nvvm.wgmma_scale_in<neg>, scaleB = #nvvm.wgmma_scale_in<neg>, scaleD = #nvvm.wgmma_scale_out<zero>, shape = #nvvm.shape<m = 64, n = 32, k = 16>, typeA = #nvvm.wgmma_type<f16>, typeB = #nvvm.wgmma_type<f16>, typeD = #nvvm.wgmma_type<f32>}> : (!llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>, i64, i64) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>
    "func.return"(%5) : (!llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_51 {
            input: r#"llvm.func @convert_f6x2_to_bf16x2_e2m3(%src : vector<2xi8>, %scale_factor : i16) {
  %res1 = nvvm.convert.f6x2.to.bf16x2 %src : vector<2xi8> (f6E2M3FN) -> vector<2xbf16>
  %res2 = nvvm.convert.f6x2.to.bf16x2 %src {relu = true} : vector<2xi8> (f6E2M3FN) -> vector<2xbf16>
  %res3 = nvvm.convert.f6x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f6E2M3FN) -> vector<2xbf16>
  %res4 = nvvm.convert.f6x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f6E2M3FN) -> vector<2xbf16>
  %res5 = nvvm.convert.f6x2.to.bf16x2 %src, %scale_factor : vector<2xi8> (f6E2M3FN) -> vector<2xbf16>
  llvm.return
}

llvm.func @convert_f6x2_to_bf16x2_e3m2(%src : vector<2xi8>, %scale_factor : i16) {
  %res1 = nvvm.convert.f6x2.to.bf16x2 %src : vector<2xi8> (f6E3M2FN) -> vector<2xbf16>
  %res2 = nvvm.convert.f6x2.to.bf16x2 %src {relu = true} : vector<2xi8> (f6E3M2FN) -> vector<2xbf16>
  %res3 = nvvm.convert.f6x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f6E3M2FN) -> vector<2xbf16>
  %res4 = nvvm.convert.f6x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f6E3M2FN) -> vector<2xbf16>
  %res5 = nvvm.convert.f6x2.to.bf16x2 %src, %scale_factor : vector<2xi8> (f6E3M2FN) -> vector<2xbf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f6x2_to_bf16x2_e2m3(%arg0: vector<2xi8>, %arg1: i16) {
    %0 = nvvm.convert.f6x2.to.bf16x2 %arg0 : vector<2xi8>(f6E2M3FN) -> vector<2xbf16>
    %1 = nvvm.convert.f6x2.to.bf16x2 %arg0 {relu = true} : vector<2xi8>(f6E2M3FN) -> vector<2xbf16>
    %2 = nvvm.convert.f6x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f6E2M3FN) -> vector<2xbf16>
    %3 = nvvm.convert.f6x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f6E2M3FN) -> vector<2xbf16>
    %4 = nvvm.convert.f6x2.to.bf16x2 %arg0, %arg1 : vector<2xi8>(f6E2M3FN) -> vector<2xbf16>
    llvm.return
  }
  llvm.func @convert_f6x2_to_bf16x2_e3m2(%arg0: vector<2xi8>, %arg1: i16) {
    %0 = nvvm.convert.f6x2.to.bf16x2 %arg0 : vector<2xi8>(f6E3M2FN) -> vector<2xbf16>
    %1 = nvvm.convert.f6x2.to.bf16x2 %arg0 {relu = true} : vector<2xi8>(f6E3M2FN) -> vector<2xbf16>
    %2 = nvvm.convert.f6x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f6E3M2FN) -> vector<2xbf16>
    %3 = nvvm.convert.f6x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f6E3M2FN) -> vector<2xbf16>
    %4 = nvvm.convert.f6x2.to.bf16x2 %arg0, %arg1 : vector<2xi8>(f6E3M2FN) -> vector<2xbf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f6x2_to_bf16x2_e2m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xi8>, %arg3: i16):
    %5 = "nvvm.convert.f6x2.to.bf16x2"(%arg2) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %6 = "nvvm.convert.f6x2.to.bf16x2"(%arg2) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %7 = "nvvm.convert.f6x2.to.bf16x2"(%arg2) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %8 = "nvvm.convert.f6x2.to.bf16x2"(%arg2) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f6E2M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %9 = "nvvm.convert.f6x2.to.bf16x2"(%arg2, %arg3) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f6E2M3FN}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f6x2_to_bf16x2_e3m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>, %arg1: i16):
    %0 = "nvvm.convert.f6x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xbf16>
    %1 = "nvvm.convert.f6x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xbf16>
    %2 = "nvvm.convert.f6x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xbf16>
    %3 = "nvvm.convert.f6x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f6E3M2FN}> : (vector<2xi8>) -> vector<2xbf16>
    %4 = "nvvm.convert.f6x2.to.bf16x2"(%arg0, %arg1) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f6E3M2FN}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_52 {
            input: r#"llvm.func @test_prmt_default(%sel: i32, %lo: i32, %hi: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<default> %sel, %lo, %hi : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_f4e(%pos: i32, %lo: i32, %hi: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<f4e> %pos, %lo, %hi : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_b4e(%pos: i32, %lo: i32, %hi: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<b4e> %pos, %lo, %hi : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_rc8(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<rc8> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_ecl(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<ecl> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_ecr(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<ecr> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_rc16(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<rc16> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_mixed(%sel: i32, %lo: i32, %hi: i32) -> i32 {
  %r1 = nvvm.prmt #nvvm.permute_mode<default> %sel, %lo, %hi : i32

  %r2 = nvvm.prmt #nvvm.permute_mode<rc8> %sel, %r1 : i32

  %r3 = nvvm.prmt #nvvm.permute_mode<f4e> %lo, %r2, %sel : i32

  llvm.return %r3 : i32
}
"#,
            custom: r#"module {
  llvm.func @test_prmt_default(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <default> %arg0, %arg1, %arg2 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_f4e(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <f4e> %arg0, %arg1, %arg2 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_b4e(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <b4e> %arg0, %arg1, %arg2 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_rc8(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <rc8> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_ecl(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <ecl> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_ecr(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <ecr> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_rc16(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <rc16> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_mixed(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <default> %arg0, %arg1, %arg2 : i32
    %1 = nvvm.prmt <rc8> %arg0, %0 : i32
    %2 = nvvm.prmt <f4e> %arg1, %1, %arg0 : i32
    llvm.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_default", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg17: i32, %arg18: i32, %arg19: i32):
    %9 = "nvvm.prmt"(%arg18, %arg19, %arg17) <{mode = #nvvm.permute_mode<default>}> : (i32, i32, i32) -> i32
    "llvm.return"(%9) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_f4e", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: i32, %arg15: i32, %arg16: i32):
    %8 = "nvvm.prmt"(%arg15, %arg16, %arg14) <{mode = #nvvm.permute_mode<f4e>}> : (i32, i32, i32) -> i32
    "llvm.return"(%8) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_b4e", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg11: i32, %arg12: i32, %arg13: i32):
    %7 = "nvvm.prmt"(%arg12, %arg13, %arg11) <{mode = #nvvm.permute_mode<b4e>}> : (i32, i32, i32) -> i32
    "llvm.return"(%7) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_rc8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: i32, %arg10: i32):
    %6 = "nvvm.prmt"(%arg10, %arg9) <{mode = #nvvm.permute_mode<rc8>}> : (i32, i32) -> i32
    "llvm.return"(%6) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_ecl", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: i32, %arg8: i32):
    %5 = "nvvm.prmt"(%arg8, %arg7) <{mode = #nvvm.permute_mode<ecl>}> : (i32, i32) -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_ecr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: i32, %arg6: i32):
    %4 = "nvvm.prmt"(%arg6, %arg5) <{mode = #nvvm.permute_mode<ecr>}> : (i32, i32) -> i32
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_rc16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: i32, %arg4: i32):
    %3 = "nvvm.prmt"(%arg4, %arg3) <{mode = #nvvm.permute_mode<rc16>}> : (i32, i32) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_mixed", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
    %0 = "nvvm.prmt"(%arg1, %arg2, %arg0) <{mode = #nvvm.permute_mode<default>}> : (i32, i32, i32) -> i32
    %1 = "nvvm.prmt"(%0, %arg0) <{mode = #nvvm.permute_mode<rc8>}> : (i32, i32) -> i32
    %2 = "nvvm.prmt"(%1, %arg0, %arg1) <{mode = #nvvm.permute_mode<f4e>}> : (i32, i32, i32) -> i32
    "llvm.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_53 {
            input: r#"llvm.func @convert_f8x2_to_bf16x2_ue8m0(%src : vector<2xi8>) {
  %res1 = nvvm.convert.f8x2.to.bf16x2 %src : vector<2xi8> (f8E8M0FNU)-> vector<2xbf16>
  llvm.return
}

llvm.func @convert_f8x2_to_bf16x2_e4m3(%src : vector<2xi8>, %scale_factor : i16) {
  %res1 = nvvm.convert.f8x2.to.bf16x2 %src : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res2 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true} : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res3 = nvvm.convert.f8x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res4 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  %res5 = nvvm.convert.f8x2.to.bf16x2 %src, %scale_factor : vector<2xi8> (f8E4M3FN) -> vector<2xbf16>
  llvm.return
}

llvm.func @convert_f8x2_to_bf16x2_e5m2(%src : vector<2xi8>, %scale_factor : i16) {
  %res1 = nvvm.convert.f8x2.to.bf16x2 %src : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res2 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true} : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res3 = nvvm.convert.f8x2.to.bf16x2 %src {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res4 = nvvm.convert.f8x2.to.bf16x2 %src {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  %res5 = nvvm.convert.f8x2.to.bf16x2 %src, %scale_factor : vector<2xi8> (f8E5M2) -> vector<2xbf16>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f8x2_to_bf16x2_ue8m0(%arg0: vector<2xi8>) {
    %0 = nvvm.convert.f8x2.to.bf16x2 %arg0 : vector<2xi8>(f8E8M0FNU) -> vector<2xbf16>
    llvm.return
  }
  llvm.func @convert_f8x2_to_bf16x2_e4m3(%arg0: vector<2xi8>, %arg1: i16) {
    %0 = nvvm.convert.f8x2.to.bf16x2 %arg0 : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %1 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true} : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %2 = nvvm.convert.f8x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %3 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    %4 = nvvm.convert.f8x2.to.bf16x2 %arg0, %arg1 : vector<2xi8>(f8E4M3FN) -> vector<2xbf16>
    llvm.return
  }
  llvm.func @convert_f8x2_to_bf16x2_e5m2(%arg0: vector<2xi8>, %arg1: i16) {
    %0 = nvvm.convert.f8x2.to.bf16x2 %arg0 : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %1 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true} : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %2 = nvvm.convert.f8x2.to.bf16x2 %arg0 {sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %3 = nvvm.convert.f8x2.to.bf16x2 %arg0 {relu = true, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    %4 = nvvm.convert.f8x2.to.bf16x2 %arg0, %arg1 : vector<2xi8>(f8E5M2) -> vector<2xbf16>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_bf16x2_ue8m0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: vector<2xi8>):
    %10 = "nvvm.convert.f8x2.to.bf16x2"(%arg4) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E8M0FNU}> : (vector<2xi8>) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_bf16x2_e4m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xi8>, %arg3: i16):
    %5 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %6 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %7 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %8 = "nvvm.convert.f8x2.to.bf16x2"(%arg2) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f8E4M3FN}> : (vector<2xi8>) -> vector<2xbf16>
    %9 = "nvvm.convert.f8x2.to.bf16x2"(%arg2, %arg3) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E4M3FN}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xi8>, i16)>, linkage = #llvm.linkage<external>, sym_name = "convert_f8x2_to_bf16x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xi8>, %arg1: i16):
    %0 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %1 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<none>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %2 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = false, sat = #nvvm.sat_mode<satfinite>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %3 = "nvvm.convert.f8x2.to.bf16x2"(%arg0) <{relu = true, sat = #nvvm.sat_mode<satfinite>, srcType = f8E5M2}> : (vector<2xi8>) -> vector<2xbf16>
    %4 = "nvvm.convert.f8x2.to.bf16x2"(%arg0, %arg1) <{relu = false, sat = #nvvm.sat_mode<none>, srcType = f8E5M2}> : (vector<2xi8>, i16) -> vector<2xbf16>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_54 {
            input: r#"// f32 divf — rounded, all 8 forms (4 rounding modes × 2 ftz states).
llvm.func @divf_f32(%a : f32, %b : f32) -> f32 {
  %r1 = nvvm.divf %a,  %b  {rnd = #nvvm.fp_rnd_mode<rn>} : f32
  %r2 = nvvm.divf %r1, %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
  %r3 = nvvm.divf %r2, %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
  %r4 = nvvm.divf %r3, %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
  %r5 = nvvm.divf %r4, %r4 {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f32
  %r6 = nvvm.divf %r5, %r5 {rnd = #nvvm.fp_rnd_mode<rz>, ftz = true} : f32
  %r7 = nvvm.divf %r6, %r6 {rnd = #nvvm.fp_rnd_mode<rm>, ftz = true} : f32
  %r8 = nvvm.divf %r7, %r7 {rnd = #nvvm.fp_rnd_mode<rp>, ftz = true} : f32
  llvm.return %r8 : f32
}

// f64 divf — rounded, all 4 forms (no ftz).
llvm.func @divf_f64(%a : f64, %b : f64) -> f64 {
  %r1 = nvvm.divf %a,  %b  {rnd = #nvvm.fp_rnd_mode<rn>} : f64
  %r2 = nvvm.divf %r1, %r1 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
  %r3 = nvvm.divf %r2, %r2 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
  %r4 = nvvm.divf %r3, %r3 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
  llvm.return %r4 : f64
}

// divf.approx — 2 forms.
llvm.func @divf_approx(%a : f32, %b : f32) -> f32 {
  %r1 = nvvm.divf %a,  %b  {approx = true} : f32
  %r2 = nvvm.divf %r1, %r1 {approx = true, ftz = true} : f32
  llvm.return %r2 : f32
}

// divf.full — 2 forms.
llvm.func @divf_full(%a : f32, %b : f32) -> f32 {
  %r1 = nvvm.divf %a,  %b  {full = true} : f32
  %r2 = nvvm.divf %r1, %r1 {full = true, ftz = true} : f32
  llvm.return %r2 : f32
}
"#,
            custom: r#"module {
  llvm.func @divf_f32(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.divf %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %1 = nvvm.divf %0, %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %2 = nvvm.divf %1, %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %3 = nvvm.divf %2, %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %4 = nvvm.divf %3, %3 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %5 = nvvm.divf %4, %4 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %6 = nvvm.divf %5, %5 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %7 = nvvm.divf %6, %6 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>} : f32
    llvm.return %7 : f32
  }
  llvm.func @divf_f64(%arg0: f64, %arg1: f64) -> f64 {
    %0 = nvvm.divf %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>} : f64
    %1 = nvvm.divf %0, %0 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
    %2 = nvvm.divf %1, %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
    %3 = nvvm.divf %2, %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
    llvm.return %3 : f64
  }
  llvm.func @divf_approx(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.divf %arg0, %arg1 {approx = true} : f32
    %1 = nvvm.divf %0, %0 {approx = true, ftz = true} : f32
    llvm.return %1 : f32
  }
  llvm.func @divf_full(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.divf %arg0, %arg1 {full = true} : f32
    %1 = nvvm.divf %0, %0 {ftz = true, full = true} : f32
    llvm.return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "divf_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32, %arg7: f32):
    %8 = "nvvm.divf"(%arg6, %arg7) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32, f32) -> f32
    %9 = "nvvm.divf"(%8, %8) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32, f32) -> f32
    %10 = "nvvm.divf"(%9, %9) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32, f32) -> f32
    %11 = "nvvm.divf"(%10, %10) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32, f32) -> f32
    %12 = "nvvm.divf"(%11, %11) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f32, f32) -> f32
    %13 = "nvvm.divf"(%12, %12) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f32, f32) -> f32
    %14 = "nvvm.divf"(%13, %13) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f32, f32) -> f32
    %15 = "nvvm.divf"(%14, %14) <{approx = false, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f32, f32) -> f32
    "llvm.return"(%15) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "divf_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f64, %arg5: f64):
    %4 = "nvvm.divf"(%arg4, %arg5) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (f64, f64) -> f64
    %5 = "nvvm.divf"(%4, %4) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rz>}> : (f64, f64) -> f64
    %6 = "nvvm.divf"(%5, %5) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rm>}> : (f64, f64) -> f64
    %7 = "nvvm.divf"(%6, %6) <{approx = false, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<rp>}> : (f64, f64) -> f64
    "llvm.return"(%7) : (f64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "divf_approx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %2 = "nvvm.divf"(%arg2, %arg3) <{approx = true, ftz = false, full = false, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    %3 = "nvvm.divf"(%2, %2) <{approx = true, ftz = true, full = false, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    "llvm.return"(%3) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "divf_full", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.divf"(%arg0, %arg1) <{approx = false, ftz = false, full = true, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    %1 = "nvvm.divf"(%0, %0) <{approx = false, ftz = true, full = true, rnd = #nvvm.fp_rnd_mode<none>}> : (f32, f32) -> f32
    "llvm.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_55 {
            input: r#"llvm.func @convert_f32x2_to_f8x2_e4m3(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E4M3FN)
  %res2 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E4M3FN)
  llvm.return
}

llvm.func @convert_f32x2_to_f8x2_e5m2(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E5M2)
  %res2 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E5M2)
  llvm.return
}

llvm.func @convert_f32x2_to_f8x2_ue8m0(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rz>} : i16 (f8E8M0FNU)
  %res2 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rp>} : i16 (f8E8M0FNU)
  %res3 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E8M0FNU)
  %res4 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>} : i16 (f8E8M0FNU)
  llvm.return
}

llvm.func @convert_f32x2_to_f8x2_vector_return(%srcA : f32, %srcB : f32) {
  %res1 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E4M3FN)
  %res2 = nvvm.convert.f32x2.to.f8x2 %srcA, %srcB {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8> (f8E4M3FN)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_f32x2_to_f8x2_e4m3(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E4M3FN)
    %1 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E4M3FN)
    llvm.return
  }
  llvm.func @convert_f32x2_to_f8x2_e5m2(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E5M2)
    %1 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E5M2)
    llvm.return
  }
  llvm.func @convert_f32x2_to_f8x2_ue8m0(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rz>} : i16(f8E8M0FNU)
    %1 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rp>} : i16(f8E8M0FNU)
    %2 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E8M0FNU)
    %3 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>} : i16(f8E8M0FNU)
    llvm.return
  }
  llvm.func @convert_f32x2_to_f8x2_vector_return(%arg0: f32, %arg1: f32) {
    %0 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E4M3FN)
    %1 = nvvm.convert.f32x2.to.f8x2 %arg0, %arg1 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xi8>(f8E4M3FN)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_f8x2_e4m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32, %arg7: f32):
    %8 = "nvvm.convert.f32x2.to.f8x2"(%arg6, %arg7) <{dstTy = f8E4M3FN, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    %9 = "nvvm.convert.f32x2.to.f8x2"(%arg6, %arg7) <{dstTy = f8E4M3FN, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_f8x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f32, %arg5: f32):
    %6 = "nvvm.convert.f32x2.to.f8x2"(%arg4, %arg5) <{dstTy = f8E5M2, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    %7 = "nvvm.convert.f32x2.to.f8x2"(%arg4, %arg5) <{dstTy = f8E5M2, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_f8x2_ue8m0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %2 = "nvvm.convert.f32x2.to.f8x2"(%arg2, %arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> i16
    %3 = "nvvm.convert.f32x2.to.f8x2"(%arg2, %arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> i16
    %4 = "nvvm.convert.f32x2.to.f8x2"(%arg2, %arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    %5 = "nvvm.convert.f32x2.to.f8x2"(%arg2, %arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_f32x2_to_f8x2_vector_return", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "nvvm.convert.f32x2.to.f8x2"(%arg0, %arg1) <{dstTy = f8E4M3FN, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> vector<2xi8>
    %1 = "nvvm.convert.f32x2.to.f8x2"(%arg0, %arg1) <{dstTy = f8E4M3FN, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32, f32) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_56 {
            input: r#"llvm.func @convert_float_to_tf32_rna(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rna>}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rna_sf(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rna>, sat = #nvvm.sat_mode<satfinite>}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rn(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rn>}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rn_relu(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rn>, relu=true}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rn_sf(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rn_relu_sf(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rn>, relu=true, sat = #nvvm.sat_mode<satfinite>}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rz(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rz>}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rz_relu(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rz>, relu=true}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rz_sf(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>}
  llvm.return %res : i32
}

llvm.func @convert_float_to_tf32_rz_relu_sf(%src : f32) -> i32 {
  %res = nvvm.convert.float.to.tf32 %src {rnd = #nvvm.fp_rnd_mode<rz>, relu=true, sat = #nvvm.sat_mode<satfinite>}
  llvm.return %res : i32
}
"#,
            custom: r#"module {
  llvm.func @convert_float_to_tf32_rna(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {rnd = #nvvm.fp_rnd_mode<rna>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rna_sf(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {rnd = #nvvm.fp_rnd_mode<rna>, sat = #nvvm.sat_mode<satfinite>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rn(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {rnd = #nvvm.fp_rnd_mode<rn>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rn_relu(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rn_sf(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rn_relu_sf(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rz(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {rnd = #nvvm.fp_rnd_mode<rz>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rz_relu(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {relu = true, rnd = #nvvm.fp_rnd_mode<rz>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rz_sf(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>}
    llvm.return %0 : i32
  }
  llvm.func @convert_float_to_tf32_rz_relu_sf(%arg0: f32) -> i32 {
    %0 = nvvm.convert.float.to.tf32 %arg0 {relu = true, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>}
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rna", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: f32):
    %9 = "nvvm.convert.float.to.tf32"(%arg9) <{relu = false, rnd = #nvvm.fp_rnd_mode<rna>, sat = #nvvm.sat_mode<none>}> : (f32) -> i32
    "llvm.return"(%9) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rna_sf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: f32):
    %8 = "nvvm.convert.float.to.tf32"(%arg8) <{relu = false, rnd = #nvvm.fp_rnd_mode<rna>, sat = #nvvm.sat_mode<satfinite>}> : (f32) -> i32
    "llvm.return"(%8) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rn", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: f32):
    %7 = "nvvm.convert.float.to.tf32"(%arg7) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32) -> i32
    "llvm.return"(%7) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rn_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32):
    %6 = "nvvm.convert.float.to.tf32"(%arg6) <{relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32) -> i32
    "llvm.return"(%6) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rn_sf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: f32):
    %5 = "nvvm.convert.float.to.tf32"(%arg5) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32) -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rn_relu_sf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: f32):
    %4 = "nvvm.convert.float.to.tf32"(%arg4) <{relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (f32) -> i32
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: f32):
    %3 = "nvvm.convert.float.to.tf32"(%arg3) <{relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f32) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rz_relu", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32):
    %2 = "nvvm.convert.float.to.tf32"(%arg2) <{relu = true, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f32) -> i32
    "llvm.return"(%2) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rz_sf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: f32):
    %1 = "nvvm.convert.float.to.tf32"(%arg1) <{relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>}> : (f32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (f32)>, linkage = #llvm.linkage<external>, sym_name = "convert_float_to_tf32_rz_relu_sf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f32):
    %0 = "nvvm.convert.float.to.tf32"(%arg0) <{relu = true, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>}> : (f32) -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_57 {
            input: r#"llvm.func @mbarrier_test_wait_state(%barrier: !llvm.ptr, %state : i64) {
  %0 = nvvm.mbarrier.test.wait %barrier, %state : !llvm.ptr, i64 -> i1
  %1 = nvvm.mbarrier.test.wait %barrier, %state {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1

  %2 = nvvm.mbarrier.test.wait %barrier, %state {relaxed = true} : !llvm.ptr, i64 -> i1
  %3 = nvvm.mbarrier.test.wait %barrier, %state {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
  llvm.return
}

llvm.func @mbarrier_test_wait_shared_state(%barrier: !llvm.ptr<3>, %state : i64) {
  %0 = nvvm.mbarrier.test.wait %barrier, %state : !llvm.ptr<3>, i64 -> i1
  %1 = nvvm.mbarrier.test.wait %barrier, %state {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1

  %2 = nvvm.mbarrier.test.wait %barrier, %state {relaxed = true} : !llvm.ptr<3>, i64 -> i1
  %3 = nvvm.mbarrier.test.wait %barrier, %state {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1
  llvm.return
}

llvm.func @mbarrier_test_wait_phase(%barrier: !llvm.ptr, %phase : i32) {
  %0 = nvvm.mbarrier.test.wait %barrier, %phase : !llvm.ptr, i32 -> i1
  %1 = nvvm.mbarrier.test.wait %barrier, %phase {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1

  %2 = nvvm.mbarrier.test.wait %barrier, %phase {relaxed = true} : !llvm.ptr, i32 -> i1
  %3 = nvvm.mbarrier.test.wait %barrier, %phase {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
  llvm.return
}

llvm.func @mbarrier_test_wait_shared_phase(%barrier: !llvm.ptr<3>, %phase : i32) {
  %0 = nvvm.mbarrier.test.wait %barrier, %phase : !llvm.ptr<3>, i32 -> i1
  %1 = nvvm.mbarrier.test.wait %barrier, %phase {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1

  %2 = nvvm.mbarrier.test.wait %barrier, %phase {relaxed = true} : !llvm.ptr<3>, i32 -> i1
  %3 = nvvm.mbarrier.test.wait %barrier, %phase {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_test_wait_state(%arg0: !llvm.ptr, %arg1: i64) {
    %0 = nvvm.mbarrier.test.wait %arg0, %arg1 : !llvm.ptr, i64 -> i1
    %1 = nvvm.mbarrier.test.wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
    %2 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true} : !llvm.ptr, i64 -> i1
    %3 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
    llvm.return
  }
  llvm.func @mbarrier_test_wait_shared_state(%arg0: !llvm.ptr<3>, %arg1: i64) {
    %0 = nvvm.mbarrier.test.wait %arg0, %arg1 : !llvm.ptr<3>, i64 -> i1
    %1 = nvvm.mbarrier.test.wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1
    %2 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true} : !llvm.ptr<3>, i64 -> i1
    %3 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1
    llvm.return
  }
  llvm.func @mbarrier_test_wait_phase(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = nvvm.mbarrier.test.wait %arg0, %arg1 : !llvm.ptr, i32 -> i1
    %1 = nvvm.mbarrier.test.wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
    %2 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true} : !llvm.ptr, i32 -> i1
    %3 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
    llvm.return
  }
  llvm.func @mbarrier_test_wait_shared_phase(%arg0: !llvm.ptr<3>, %arg1: i32) {
    %0 = nvvm.mbarrier.test.wait %arg0, %arg1 : !llvm.ptr<3>, i32 -> i1
    %1 = nvvm.mbarrier.test.wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1
    %2 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true} : !llvm.ptr<3>, i32 -> i1
    %3 = nvvm.mbarrier.test.wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_test_wait_state", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr, %arg7: i64):
    %12 = "nvvm.mbarrier.test.wait"(%arg6, %arg7) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64) -> i1
    %13 = "nvvm.mbarrier.test.wait"(%arg6, %arg7) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64) -> i1
    %14 = "nvvm.mbarrier.test.wait"(%arg6, %arg7) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64) -> i1
    %15 = "nvvm.mbarrier.test.wait"(%arg6, %arg7) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i64)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_test_wait_shared_state", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<3>, %arg5: i64):
    %8 = "nvvm.mbarrier.test.wait"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i64) -> i1
    %9 = "nvvm.mbarrier.test.wait"(%arg4, %arg5) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i64) -> i1
    %10 = "nvvm.mbarrier.test.wait"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i64) -> i1
    %11 = "nvvm.mbarrier.test.wait"(%arg4, %arg5) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i64) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_test_wait_phase", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr, %arg3: i32):
    %4 = "nvvm.mbarrier.test.wait"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i1
    %5 = "nvvm.mbarrier.test.wait"(%arg2, %arg3) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i1
    %6 = "nvvm.mbarrier.test.wait"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i1
    %7 = "nvvm.mbarrier.test.wait"(%arg2, %arg3) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_test_wait_shared_phase", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i32):
    %0 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i1
    %1 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i1
    %2 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i1
    %3 = "nvvm.mbarrier.test.wait"(%arg0, %arg1) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_58 {
            input: r#"llvm.func @convert_bf16x2_to_f8x2_ue8m0(%src : vector<2xbf16>) {
  %res1 = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rz>} : vector<2xbf16> -> i16 (f8E8M0FNU)
  %res2 = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rp>} : vector<2xbf16> -> i16 (f8E8M0FNU)
  %res3 = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16 (f8E8M0FNU)
  %res4 = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16 (f8E8M0FNU)
  llvm.return
}


llvm.func @convert_bf16x2_to_f8x2_e4m3(%srcA : vector<2xbf16>) {
  %res1 = nvvm.convert.bf16x2.to.f8x2 %srcA {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16 (f8E4M3FN)
  %res2 = nvvm.convert.bf16x2.to.f8x2 %srcA {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16 (f8E4M3FN)
  llvm.return
}

llvm.func @convert_bf16x2_to_f8x2_e5m2(%srcA : vector<2xbf16>) {
  %res1 = nvvm.convert.bf16x2.to.f8x2 %srcA {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8> (f8E5M2)
  %res2 = nvvm.convert.bf16x2.to.f8x2 %srcA {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8> (f8E5M2)
  llvm.return
}

llvm.func @convert_bf16x2_to_f8x2_vector_return(%src : vector<2xbf16>) {
  %res1 = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rz>} : vector<2xbf16> -> vector<2xi8> (f8E8M0FNU)
  %res2 = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8> (f8E8M0FNU)
  %res3 = nvvm.convert.bf16x2.to.f8x2 %src {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8> (f8E4M3FN)
  %res4 = nvvm.convert.bf16x2.to.f8x2 %src {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8> (f8E5M2)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @convert_bf16x2_to_f8x2_ue8m0(%arg0: vector<2xbf16>) {
    %0 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rz>} : vector<2xbf16> -> i16(f8E8M0FNU)
    %1 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rp>} : vector<2xbf16> -> i16(f8E8M0FNU)
    %2 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16(f8E8M0FNU)
    %3 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16(f8E8M0FNU)
    llvm.return
  }
  llvm.func @convert_bf16x2_to_f8x2_e4m3(%arg0: vector<2xbf16>) {
    %0 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16(f8E4M3FN)
    %1 = nvvm.convert.bf16x2.to.f8x2 %arg0 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> i16(f8E4M3FN)
    llvm.return
  }
  llvm.func @convert_bf16x2_to_f8x2_e5m2(%arg0: vector<2xbf16>) {
    %0 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8>(f8E5M2)
    %1 = nvvm.convert.bf16x2.to.f8x2 %arg0 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8>(f8E5M2)
    llvm.return
  }
  llvm.func @convert_bf16x2_to_f8x2_vector_return(%arg0: vector<2xbf16>) {
    %0 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rz>} : vector<2xbf16> -> vector<2xi8>(f8E8M0FNU)
    %1 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8>(f8E8M0FNU)
    %2 = nvvm.convert.bf16x2.to.f8x2 %arg0 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8>(f8E4M3FN)
    %3 = nvvm.convert.bf16x2.to.f8x2 %arg0 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>} : vector<2xbf16> -> vector<2xi8>(f8E5M2)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_f8x2_ue8m0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: vector<2xbf16>):
    %8 = "nvvm.convert.bf16x2.to.f8x2"(%arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (vector<2xbf16>) -> i16
    %9 = "nvvm.convert.bf16x2.to.f8x2"(%arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (vector<2xbf16>) -> i16
    %10 = "nvvm.convert.bf16x2.to.f8x2"(%arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> i16
    %11 = "nvvm.convert.bf16x2.to.f8x2"(%arg3) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_f8x2_e4m3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: vector<2xbf16>):
    %6 = "nvvm.convert.bf16x2.to.f8x2"(%arg2) <{dstTy = f8E4M3FN, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> i16
    %7 = "nvvm.convert.bf16x2.to.f8x2"(%arg2) <{dstTy = f8E4M3FN, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> i16
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_f8x2_e5m2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: vector<2xbf16>):
    %4 = "nvvm.convert.bf16x2.to.f8x2"(%arg1) <{dstTy = f8E5M2, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> vector<2xi8>
    %5 = "nvvm.convert.bf16x2.to.f8x2"(%arg1) <{dstTy = f8E5M2, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<2xbf16>)>, linkage = #llvm.linkage<external>, sym_name = "convert_bf16x2_to_f8x2_vector_return", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xbf16>):
    %0 = "nvvm.convert.bf16x2.to.f8x2"(%arg0) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (vector<2xbf16>) -> vector<2xi8>
    %1 = "nvvm.convert.bf16x2.to.f8x2"(%arg0) <{dstTy = f8E8M0FNU, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> vector<2xi8>
    %2 = "nvvm.convert.bf16x2.to.f8x2"(%arg0) <{dstTy = f8E4M3FN, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> vector<2xi8>
    %3 = "nvvm.convert.bf16x2.to.f8x2"(%arg0) <{dstTy = f8E5M2, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<2xbf16>) -> vector<2xi8>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_59 {
            input: r#"llvm.func @tma_store_reduce_2d(%src : !llvm.ptr<3>, %tma_desc : !llvm.ptr, %d0 : i32, %d1 : i32, %ch : i64) {
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<or>}  : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, !llvm.ptr<3>

  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<or>}  : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, !llvm.ptr<3>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tma_store_reduce_2d(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr, %arg2: i32, %arg3: i32, %arg4: i64) {
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<or>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<or>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, <3>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr, i32, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_store_reduce_2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr, %arg2: i32, %arg3: i32, %arg4: i64):
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<add>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<min>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<max>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<inc>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<dec>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<and>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<or>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<xor>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<add>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<min>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<max>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<inc>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<dec>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<and>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<or>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<xor>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_60 {
            input: r#"// f16 + f16 -> f16
llvm.func @fadd_f16_f16(%a : f16, %b : f16) -> f16 {
  %f1 = nvvm.addf %a, %b : f16
  %f2 = nvvm.addf %f1, %f1 {rnd = #nvvm.fp_rnd_mode<rn>} : f16
  %f3 = nvvm.addf %f2, %f2 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f16
  %f4 = nvvm.addf %f3, %f3 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>, ftz=true} : f16
  llvm.return %f4 : f16
}

// bf16 + bf16 -> bf16
llvm.func @fadd_bf16_bf16(%a : bf16, %b : bf16) -> bf16 {
  %f1 = nvvm.addf %a, %b : bf16
  %f2 = nvvm.addf %f1, %f1 {rnd = #nvvm.fp_rnd_mode<rn>} : bf16
  llvm.return %f2 : bf16
}

// f32 + f32 -> f32
llvm.func @fadd_f32_f32(%a : f32, %b : f32) -> f32 {
  %f1 = nvvm.addf %a, %b : f32
  %f2 = nvvm.addf %f1, %f1 {rnd = #nvvm.fp_rnd_mode<rn>} : f32
  %f3 = nvvm.addf %f2, %f2 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f32
  %f4 = nvvm.addf %f3, %f3 {rnd = #nvvm.fp_rnd_mode<rn>, ftz=true} : f32
  %f5 = nvvm.addf %f4, %f4 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>, ftz=true} : f32
  %f6 = nvvm.addf %f5, %f5 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
  %f7 = nvvm.addf %f6, %f6 {rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>} : f32
  %f8 = nvvm.addf %f7, %f7 {rnd = #nvvm.fp_rnd_mode<rm>, ftz=true} : f32
  %f9 = nvvm.addf %f8, %f8 {rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>, ftz=true} : f32
  %f10 = nvvm.addf %f9, %f9 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
  %f11 = nvvm.addf %f10, %f10 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>} : f32
  %f12 = nvvm.addf %f11, %f11 {rnd = #nvvm.fp_rnd_mode<rp>, ftz=true} : f32
  %f13 = nvvm.addf %f12, %f12 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>, ftz=true} : f32
  %f14 = nvvm.addf %f13, %f13 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
  %f15 = nvvm.addf %f14, %f14 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>} : f32
  %f16 = nvvm.addf %f15, %f15 {rnd = #nvvm.fp_rnd_mode<rz>, ftz=true} : f32
  %f17 = nvvm.addf %f16, %f16 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>, ftz=true} : f32
  llvm.return %f17 : f32
}

// f64 + f64 -> f64
llvm.func @fadd_f64_f64(%a : f64, %b : f64) -> f64 {
  %f1 = nvvm.addf %a, %b : f64
  %f2 = nvvm.addf %f1, %f1 {rnd = #nvvm.fp_rnd_mode<rn>} : f64
  %f3 = nvvm.addf %f2, %f2 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
  %f4 = nvvm.addf %f3, %f3 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
  %f5 = nvvm.addf %f4, %f4 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
  llvm.return %f5 : f64
}
"#,
            custom: r#"module {
  llvm.func @fadd_f16_f16(%arg0: f16, %arg1: f16) -> f16 {
    %0 = nvvm.addf %arg0, %arg1 : f16
    %1 = nvvm.addf %0, %0 {rnd = #nvvm.fp_rnd_mode<rn>} : f16
    %2 = nvvm.addf %1, %1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f16
    %3 = nvvm.addf %2, %2 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f16
    llvm.return %3 : f16
  }
  llvm.func @fadd_bf16_bf16(%arg0: bf16, %arg1: bf16) -> bf16 {
    %0 = nvvm.addf %arg0, %arg1 : bf16
    %1 = nvvm.addf %0, %0 {rnd = #nvvm.fp_rnd_mode<rn>} : bf16
    llvm.return %1 : bf16
  }
  llvm.func @fadd_f32_f32(%arg0: f32, %arg1: f32) -> f32 {
    %0 = nvvm.addf %arg0, %arg1 : f32
    %1 = nvvm.addf %0, %0 {rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %2 = nvvm.addf %1, %1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f32
    %3 = nvvm.addf %2, %2 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %4 = nvvm.addf %3, %3 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f32
    %5 = nvvm.addf %4, %4 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %6 = nvvm.addf %5, %5 {rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>} : f32
    %7 = nvvm.addf %6, %6 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %8 = nvvm.addf %7, %7 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>} : f32
    %9 = nvvm.addf %8, %8 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %10 = nvvm.addf %9, %9 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>} : f32
    %11 = nvvm.addf %10, %10 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %12 = nvvm.addf %11, %11 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>} : f32
    %13 = nvvm.addf %12, %12 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %14 = nvvm.addf %13, %13 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>} : f32
    %15 = nvvm.addf %14, %14 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %16 = nvvm.addf %15, %15 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>} : f32
    llvm.return %16 : f32
  }
  llvm.func @fadd_f64_f64(%arg0: f64, %arg1: f64) -> f64 {
    %0 = nvvm.addf %arg0, %arg1 : f64
    %1 = nvvm.addf %0, %0 {rnd = #nvvm.fp_rnd_mode<rn>} : f64
    %2 = nvvm.addf %1, %1 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
    %3 = nvvm.addf %2, %2 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
    %4 = nvvm.addf %3, %3 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
    llvm.return %4 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f16 (f16, f16)>, linkage = #llvm.linkage<external>, sym_name = "fadd_f16_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f16, %arg7: f16):
    %24 = "nvvm.addf"(%arg6, %arg7) <{ftz = false, rnd = #nvvm.fp_rnd_mode<none>, sat = #nvvm.sat_mode<none>}> : (f16, f16) -> f16
    %25 = "nvvm.addf"(%24, %24) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f16, f16) -> f16
    %26 = "nvvm.addf"(%25, %25) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f16, f16) -> f16
    %27 = "nvvm.addf"(%26, %26) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f16, f16) -> f16
    "llvm.return"(%27) : (f16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<bf16 (bf16, bf16)>, linkage = #llvm.linkage<external>, sym_name = "fadd_bf16_bf16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: bf16, %arg5: bf16):
    %22 = "nvvm.addf"(%arg4, %arg5) <{ftz = false, rnd = #nvvm.fp_rnd_mode<none>, sat = #nvvm.sat_mode<none>}> : (bf16, bf16) -> bf16
    %23 = "nvvm.addf"(%22, %22) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (bf16, bf16) -> bf16
    "llvm.return"(%23) : (bf16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fadd_f32_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: f32, %arg3: f32):
    %5 = "nvvm.addf"(%arg2, %arg3) <{ftz = false, rnd = #nvvm.fp_rnd_mode<none>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %6 = "nvvm.addf"(%5, %5) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %7 = "nvvm.addf"(%6, %6) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    %8 = "nvvm.addf"(%7, %7) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %9 = "nvvm.addf"(%8, %8) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    %10 = "nvvm.addf"(%9, %9) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %11 = "nvvm.addf"(%10, %10) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    %12 = "nvvm.addf"(%11, %11) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %13 = "nvvm.addf"(%12, %12) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    %14 = "nvvm.addf"(%13, %13) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %15 = "nvvm.addf"(%14, %14) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    %16 = "nvvm.addf"(%15, %15) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %17 = "nvvm.addf"(%16, %16) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    %18 = "nvvm.addf"(%17, %17) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %19 = "nvvm.addf"(%18, %18) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    %20 = "nvvm.addf"(%19, %19) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f32, f32) -> f32
    %21 = "nvvm.addf"(%20, %20) <{ftz = true, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>}> : (f32, f32) -> f32
    "llvm.return"(%21) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "fadd_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64):
    %0 = "nvvm.addf"(%arg0, %arg1) <{ftz = false, rnd = #nvvm.fp_rnd_mode<none>, sat = #nvvm.sat_mode<none>}> : (f64, f64) -> f64
    %1 = "nvvm.addf"(%0, %0) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f64, f64) -> f64
    %2 = "nvvm.addf"(%1, %1) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<none>}> : (f64, f64) -> f64
    %3 = "nvvm.addf"(%2, %2) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (f64, f64) -> f64
    %4 = "nvvm.addf"(%3, %3) <{ftz = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f64, f64) -> f64
    "llvm.return"(%4) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_61 {
            input: r#"llvm.func @fma_f16(%a: f16, %b: f16, %c: f16) -> f16 {
  %f0 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rn>} : f16
  %f1 = nvvm.fma %a, %b, %f0 {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f16
  %f2 = nvvm.fma %a, %b, %f1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f16
  %f3 = nvvm.fma %a, %b, %f2 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>, ftz = true} : f16
  %f4 = nvvm.fma %a, %b, %f3 {rnd = #nvvm.fp_rnd_mode<rn>, relu = true} : f16
  %f5 = nvvm.fma %a, %b, %f4 {rnd = #nvvm.fp_rnd_mode<rn>, relu = true, ftz = true} : f16
  %f6 = nvvm.fma %a, %b, %f5 {rnd = #nvvm.fp_rnd_mode<rn>, oob = true} : f16
  %f7 = nvvm.fma %a, %b, %f6 {rnd = #nvvm.fp_rnd_mode<rn>, oob = true, relu = true} : f16
  llvm.return %f7 : f16
}

llvm.func @fma_bf16(%a: bf16, %b: bf16, %c: bf16) -> bf16 {
  %f0 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rn>} : bf16
  %f1 = nvvm.fma %a, %b, %f0 {rnd = #nvvm.fp_rnd_mode<rn>, relu = true} : bf16
  %f2 = nvvm.fma %a, %b, %f1 {rnd = #nvvm.fp_rnd_mode<rn>, oob = true} : bf16
  %f3 = nvvm.fma %a, %b, %f2 {rnd = #nvvm.fp_rnd_mode<rn>, oob = true, relu = true} : bf16
  llvm.return %f3 : bf16
}

llvm.func @fma_f32_rn(%a: f32, %b: f32, %c: f32) -> f32 {
  %f0 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rn>} : f32
  %f1 = nvvm.fma %a, %b, %f0 {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f32
  %f2 = nvvm.fma %a, %b, %f1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f32
  %f3 = nvvm.fma %a, %b, %f2 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>, ftz = true} : f32
  llvm.return %f3 : f32
}

llvm.func @fma_f32_rm(%a: f32, %b: f32, %c: f32) -> f32 {
  %f0 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rm>} : f32
  %f1 = nvvm.fma %a, %b, %f0 {rnd = #nvvm.fp_rnd_mode<rm>, ftz = true} : f32
  %f2 = nvvm.fma %a, %b, %f1 {rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>} : f32
  %f3 = nvvm.fma %a, %b, %f2 {rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>, ftz = true} : f32
  llvm.return %f3 : f32
}

llvm.func @fma_f32_rp(%a: f32, %b: f32, %c: f32) -> f32 {
  %f0 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rp>} : f32
  %f1 = nvvm.fma %a, %b, %f0 {rnd = #nvvm.fp_rnd_mode<rp>, ftz = true} : f32
  %f2 = nvvm.fma %a, %b, %f1 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>} : f32
  %f3 = nvvm.fma %a, %b, %f2 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>, ftz = true} : f32
  llvm.return %f3 : f32
}

llvm.func @fma_f32_rz(%a: f32, %b: f32, %c: f32) -> f32 {
  %f0 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rz>} : f32
  %f1 = nvvm.fma %a, %b, %f0 {rnd = #nvvm.fp_rnd_mode<rz>, ftz = true} : f32
  %f2 = nvvm.fma %a, %b, %f1 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>} : f32
  %f3 = nvvm.fma %a, %b, %f2 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>, ftz = true} : f32
  llvm.return %f3 : f32
}

llvm.func @fma_f64(%a: f64, %b: f64, %c: f64) -> f64 {
  %f0 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rn>} : f64
  %f1 = nvvm.fma %a, %b, %f0 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
  %f2 = nvvm.fma %a, %b, %f1 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
  %f3 = nvvm.fma %a, %b, %f2 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
  llvm.return %f3 : f64
}
"#,
            custom: r#"module {
  llvm.func @fma_f16(%arg0: f16, %arg1: f16, %arg2: f16) -> f16 {
    %0 = nvvm.fma %arg0, %arg1, %arg2 {rnd = #nvvm.fp_rnd_mode<rn>} : f16
    %1 = nvvm.fma %arg0, %arg1, %0 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : f16
    %2 = nvvm.fma %arg0, %arg1, %1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f16
    %3 = nvvm.fma %arg0, %arg1, %2 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f16
    %4 = nvvm.fma %arg0, %arg1, %3 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>} : f16
    %5 = nvvm.fma %arg0, %arg1, %4 {ftz = true, relu = true, rnd = #nvvm.fp_rnd_mode<rn>} : f16
    %6 = nvvm.fma %arg0, %arg1, %5 {oob = true, rnd = #nvvm.fp_rnd_mode<rn>} : f16
    %7 = nvvm.fma %arg0, %arg1, %6 {oob = true, relu = true, rnd = #nvvm.fp_rnd_mode<rn>} : f16
    llvm.return %7 : f16
  }
  llvm.func @fma_bf16(%arg0: bf16, %arg1: bf16, %arg2: bf16) -> bf16 {
    %0 = nvvm.fma %arg0, %arg1, %arg2 {rnd = #nvvm.fp_rnd_mode<rn>} : bf16
    %1 = nvvm.fma %arg0, %arg1, %0 {relu = true, rnd = #nvvm.fp_rnd_mode<rn>} : bf16
    %2 = nvvm.fma %arg0, %arg1, %1 {oob = true, rnd = #nvvm.fp_rnd_mode<rn>} : bf16
    %3 = nvvm.fma %arg0, %arg1, %2 {oob = true, relu = true, rnd = #nvvm.fp_rnd_mode<rn>} : bf16
    llvm.return %3 : bf16
  }
  llvm.func @fma_f32_rn(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = nvvm.fma %arg0, %arg1, %arg2 {rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %1 = nvvm.fma %arg0, %arg1, %0 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
    %2 = nvvm.fma %arg0, %arg1, %1 {rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f32
    %3 = nvvm.fma %arg0, %arg1, %2 {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>} : f32
    llvm.return %3 : f32
  }
  llvm.func @fma_f32_rm(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = nvvm.fma %arg0, %arg1, %arg2 {rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %1 = nvvm.fma %arg0, %arg1, %0 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>} : f32
    %2 = nvvm.fma %arg0, %arg1, %1 {rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>} : f32
    %3 = nvvm.fma %arg0, %arg1, %2 {ftz = true, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>} : f32
    llvm.return %3 : f32
  }
  llvm.func @fma_f32_rp(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = nvvm.fma %arg0, %arg1, %arg2 {rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %1 = nvvm.fma %arg0, %arg1, %0 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>} : f32
    %2 = nvvm.fma %arg0, %arg1, %1 {rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>} : f32
    %3 = nvvm.fma %arg0, %arg1, %2 {ftz = true, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>} : f32
    llvm.return %3 : f32
  }
  llvm.func @fma_f32_rz(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = nvvm.fma %arg0, %arg1, %arg2 {rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %1 = nvvm.fma %arg0, %arg1, %0 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>} : f32
    %2 = nvvm.fma %arg0, %arg1, %1 {rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>} : f32
    %3 = nvvm.fma %arg0, %arg1, %2 {ftz = true, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>} : f32
    llvm.return %3 : f32
  }
  llvm.func @fma_f64(%arg0: f64, %arg1: f64, %arg2: f64) -> f64 {
    %0 = nvvm.fma %arg0, %arg1, %arg2 {rnd = #nvvm.fp_rnd_mode<rn>} : f64
    %1 = nvvm.fma %arg0, %arg1, %0 {rnd = #nvvm.fp_rnd_mode<rm>} : f64
    %2 = nvvm.fma %arg0, %arg1, %1 {rnd = #nvvm.fp_rnd_mode<rp>} : f64
    %3 = nvvm.fma %arg0, %arg1, %2 {rnd = #nvvm.fp_rnd_mode<rz>} : f64
    llvm.return %3 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f16 (f16, f16, f16)>, linkage = #llvm.linkage<external>, sym_name = "fma_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg18: f16, %arg19: f16, %arg20: f16):
    %24 = "nvvm.fma"(%arg18, %arg19, %arg20) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f16, f16, f16) -> f16
    %25 = "nvvm.fma"(%arg18, %arg19, %24) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f16, f16, f16) -> f16
    %26 = "nvvm.fma"(%arg18, %arg19, %25) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f16, f16, f16) -> f16
    %27 = "nvvm.fma"(%arg18, %arg19, %26) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f16, f16, f16) -> f16
    %28 = "nvvm.fma"(%arg18, %arg19, %27) <{ftz = false, oob = false, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f16, f16, f16) -> f16
    %29 = "nvvm.fma"(%arg18, %arg19, %28) <{ftz = true, oob = false, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f16, f16, f16) -> f16
    %30 = "nvvm.fma"(%arg18, %arg19, %29) <{ftz = false, oob = true, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f16, f16, f16) -> f16
    %31 = "nvvm.fma"(%arg18, %arg19, %30) <{ftz = false, oob = true, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f16, f16, f16) -> f16
    "llvm.return"(%31) : (f16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<bf16 (bf16, bf16, bf16)>, linkage = #llvm.linkage<external>, sym_name = "fma_bf16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg15: bf16, %arg16: bf16, %arg17: bf16):
    %20 = "nvvm.fma"(%arg15, %arg16, %arg17) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (bf16, bf16, bf16) -> bf16
    %21 = "nvvm.fma"(%arg15, %arg16, %20) <{ftz = false, oob = false, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (bf16, bf16, bf16) -> bf16
    %22 = "nvvm.fma"(%arg15, %arg16, %21) <{ftz = false, oob = true, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (bf16, bf16, bf16) -> bf16
    %23 = "nvvm.fma"(%arg15, %arg16, %22) <{ftz = false, oob = true, relu = true, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (bf16, bf16, bf16) -> bf16
    "llvm.return"(%23) : (bf16) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fma_f32_rn", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: f32, %arg13: f32, %arg14: f32):
    %16 = "nvvm.fma"(%arg12, %arg13, %arg14) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %17 = "nvvm.fma"(%arg12, %arg13, %16) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %18 = "nvvm.fma"(%arg12, %arg13, %17) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    %19 = "nvvm.fma"(%arg12, %arg13, %18) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    "llvm.return"(%19) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fma_f32_rm", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
    %12 = "nvvm.fma"(%arg9, %arg10, %arg11) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %13 = "nvvm.fma"(%arg9, %arg10, %12) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %14 = "nvvm.fma"(%arg9, %arg10, %13) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    %15 = "nvvm.fma"(%arg9, %arg10, %14) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    "llvm.return"(%15) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fma_f32_rp", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: f32, %arg7: f32, %arg8: f32):
    %8 = "nvvm.fma"(%arg6, %arg7, %arg8) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %9 = "nvvm.fma"(%arg6, %arg7, %8) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %10 = "nvvm.fma"(%arg6, %arg7, %9) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    %11 = "nvvm.fma"(%arg6, %arg7, %10) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    "llvm.return"(%11) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (f32, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "fma_f32_rz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
    %4 = "nvvm.fma"(%arg3, %arg4, %arg5) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %5 = "nvvm.fma"(%arg3, %arg4, %4) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f32, f32, f32) -> f32
    %6 = "nvvm.fma"(%arg3, %arg4, %5) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    %7 = "nvvm.fma"(%arg3, %arg4, %6) <{ftz = true, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<sat>}> : (f32, f32, f32) -> f32
    "llvm.return"(%7) : (f32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f64 (f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "fma_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64):
    %0 = "nvvm.fma"(%arg0, %arg1, %arg2) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<none>}> : (f64, f64, f64) -> f64
    %1 = "nvvm.fma"(%arg0, %arg1, %0) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rm>, sat = #nvvm.sat_mode<none>}> : (f64, f64, f64) -> f64
    %2 = "nvvm.fma"(%arg0, %arg1, %1) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rp>, sat = #nvvm.sat_mode<none>}> : (f64, f64, f64) -> f64
    %3 = "nvvm.fma"(%arg0, %arg1, %2) <{ftz = false, oob = false, relu = false, rnd = #nvvm.fp_rnd_mode<rz>, sat = #nvvm.sat_mode<none>}> : (f64, f64, f64) -> f64
    "llvm.return"(%3) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_62 {
            input: r#"llvm.func @nvvm_tcgen05_cp_128x256b(%taddr : !llvm.ptr<6>, %smem_desc : i64) {
  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_128x256b>}

  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_128x256b>, group = #nvvm.cta_group<cta_2>}

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_128x256b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>
  }
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_128x256b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>
  }
  llvm.return
}

llvm.func @nvvm_tcgen05_cp_4x256b(%taddr : !llvm.ptr<6>, %smem_desc : i64) {
  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}

  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, group = #nvvm.cta_group<cta_2>}

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_4x256b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>
  }
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_4x256b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>
  }
  llvm.return
}

llvm.func @nvvm_tcgen05_cp_128x128b(%taddr : !llvm.ptr<6>, %smem_desc : i64) {
  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_128x128b>}

  nvvm.tcgen05.cp %taddr, %smem_desc {shape = #nvvm.tcgen05_cp_shape<shape_128x128b>, group = #nvvm.cta_group<cta_2>}

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_128x128b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>
  }
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_128x128b>,
    group = #nvvm.cta_group<cta_2>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>
  }
  llvm.return
}

llvm.func @nvvm_tcgen05_cp_64x128b(%taddr : !llvm.ptr<6>, %smem_desc : i64) {
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_64x128b>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>
  }

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_64x128b>,
    group = #nvvm.cta_group<cta_2>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>
  }

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_64x128b>,
    group = #nvvm.cta_group<cta_1>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>
  }
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_64x128b>,
    group = #nvvm.cta_group<cta_2>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx2_01_23>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>
  }

  llvm.return
}

llvm.func @nvvm_tcgen05_cp_32x128b(%taddr : !llvm.ptr<6>, %smem_desc : i64) {
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_32x128b>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx4>
  }

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_32x128b>,
    group = #nvvm.cta_group<cta_2>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx4>
  }

  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_32x128b>,
    group = #nvvm.cta_group<cta_2>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx4>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>
  }
  nvvm.tcgen05.cp %taddr, %smem_desc {
    shape = #nvvm.tcgen05_cp_shape<shape_32x128b>,
    group = #nvvm.cta_group<cta_1>,
    multicast = #nvvm.tcgen05_cp_multicast<warpx4>,
    srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_cp_128x256b(%arg0: !llvm.ptr<6>, %arg1: i64) {
    nvvm.tcgen05.cp %arg0, %arg1 {shape = #nvvm.tcgen05_cp_shape<shape_128x256b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_128x256b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_128x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_128x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}
    llvm.return
  }
  llvm.func @nvvm_tcgen05_cp_4x256b(%arg0: !llvm.ptr<6>, %arg1: i64) {
    nvvm.tcgen05.cp %arg0, %arg1 {shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}
    llvm.return
  }
  llvm.func @nvvm_tcgen05_cp_128x128b(%arg0: !llvm.ptr<6>, %arg1: i64) {
    nvvm.tcgen05.cp %arg0, %arg1 {shape = #nvvm.tcgen05_cp_shape<shape_128x128b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_128x128b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_128x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, shape = #nvvm.tcgen05_cp_shape<shape_128x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}
    llvm.return
  }
  llvm.func @nvvm_tcgen05_cp_64x128b(%arg0: !llvm.ptr<6>, %arg1: i64) {
    nvvm.tcgen05.cp %arg0, %arg1 {multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>}
    nvvm.tcgen05.cp %arg0, %arg1 {multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx2_01_23>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}
    llvm.return
  }
  llvm.func @nvvm_tcgen05_cp_32x128b(%arg0: !llvm.ptr<6>, %arg1: i64) {
    nvvm.tcgen05.cp %arg0, %arg1 {multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>}
    nvvm.tcgen05.cp %arg0, %arg1 {group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}
    nvvm.tcgen05.cp %arg0, %arg1 {multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_cp_128x256b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr<6>, %arg9: i64):
    "nvvm.tcgen05.cp"(%arg8, %arg9) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x256b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg8, %arg9) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x256b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg8, %arg9) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg8, %arg9) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}> : (!llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_cp_4x256b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr<6>, %arg7: i64):
    "nvvm.tcgen05.cp"(%arg6, %arg7) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg6, %arg7) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg6, %arg7) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg6, %arg7) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_4x256b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}> : (!llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_cp_128x128b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<6>, %arg5: i64):
    "nvvm.tcgen05.cp"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x128b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x128b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<none>, shape = #nvvm.tcgen05_cp_shape<shape_128x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}> : (!llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_cp_64x128b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<6>, %arg3: i64):
    "nvvm.tcgen05.cp"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<warpx2_02_13>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx2_01_23>, shape = #nvvm.tcgen05_cp_shape<shape_64x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}> : (!llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_cp_32x128b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i64):
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>, multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b4x16_p64>}> : (!llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.cp"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_1>, multicast = #nvvm.tcgen05_cp_multicast<warpx4>, shape = #nvvm.tcgen05_cp_shape<shape_32x128b>, srcFormat = #nvvm.tcgen05_cp_src_fmt<b6x16_p32>}> : (!llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_63 {
            input: r#"llvm.func @mbarrier_try_wait_state(%barrier: !llvm.ptr, %state : i64) {
  %0 = nvvm.mbarrier.try_wait %barrier, %state : !llvm.ptr, i64 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %state {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %state {relaxed = true} : !llvm.ptr, i64 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %state {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1

  llvm.return
}

llvm.func @mbarrier_try_wait_state_with_timelimit(%barrier: !llvm.ptr, %state : i64, %ticks : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %state, %ticks : !llvm.ptr, i64, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %state, %ticks {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %state, %ticks {relaxed = true} : !llvm.ptr, i64, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %state, %ticks {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64, i32 -> i1

  llvm.return
}

llvm.func @mbarrier_try_wait_shared_state(%barrier: !llvm.ptr<3>, %state : i64) {
  %0 = nvvm.mbarrier.try_wait %barrier, %state : !llvm.ptr<3>, i64 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %state {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %state {relaxed = true} : !llvm.ptr<3>, i64 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %state {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1
  llvm.return
}

llvm.func @mbarrier_try_wait_shared_state_with_timelimit(%barrier: !llvm.ptr<3>, %state : i64, %ticks : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %state, %ticks : !llvm.ptr<3>, i64, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %state, %ticks {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %state, %ticks {relaxed = true} : !llvm.ptr<3>, i64, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %state, %ticks {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64, i32 -> i1
  llvm.return
}

llvm.func @mbarrier_try_wait_phase(%barrier: !llvm.ptr, %phase : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %phase : !llvm.ptr, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %phase {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %phase {relaxed = true} : !llvm.ptr, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %phase {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
  llvm.return
}

llvm.func @mbarrier_try_wait_phase_with_timelimit(%barrier: !llvm.ptr, %phase : i32, %ticks : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks : !llvm.ptr, i32, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {relaxed = true} : !llvm.ptr, i32, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1
  llvm.return
}

llvm.func @mbarrier_try_wait_shared_phase(%barrier: !llvm.ptr<3>, %phase : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %phase : !llvm.ptr<3>, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %phase {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %phase {relaxed = true} : !llvm.ptr<3>, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %phase {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1
  llvm.return
}

llvm.func @mbarrier_try_wait_shared_phase_with_timelimit(%barrier: !llvm.ptr<3>, %phase : i32, %ticks : i32) {
  %0 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks : !llvm.ptr<3>, i32, i32 -> i1
  %1 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32, i32 -> i1

  %2 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {relaxed = true} : !llvm.ptr<3>, i32, i32 -> i1
  %3 = nvvm.mbarrier.try_wait %barrier, %phase, %ticks {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32, i32 -> i1
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @mbarrier_try_wait_state(%arg0: !llvm.ptr, %arg1: i64) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1 : !llvm.ptr, i64 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true} : !llvm.ptr, i64 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64 -> i1
    llvm.return
  }
  llvm.func @mbarrier_try_wait_state_with_timelimit(%arg0: !llvm.ptr, %arg1: i64, %arg2: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 : !llvm.ptr, i64, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true} : !llvm.ptr, i64, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i64, i32 -> i1
    llvm.return
  }
  llvm.func @mbarrier_try_wait_shared_state(%arg0: !llvm.ptr<3>, %arg1: i64) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1 : !llvm.ptr<3>, i64 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true} : !llvm.ptr<3>, i64 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64 -> i1
    llvm.return
  }
  llvm.func @mbarrier_try_wait_shared_state_with_timelimit(%arg0: !llvm.ptr<3>, %arg1: i64, %arg2: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 : !llvm.ptr<3>, i64, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true} : !llvm.ptr<3>, i64, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i64, i32 -> i1
    llvm.return
  }
  llvm.func @mbarrier_try_wait_phase(%arg0: !llvm.ptr, %arg1: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1 : !llvm.ptr, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true} : !llvm.ptr, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32 -> i1
    llvm.return
  }
  llvm.func @mbarrier_try_wait_phase_with_timelimit(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 : !llvm.ptr, i32, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true} : !llvm.ptr, i32, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr, i32, i32 -> i1
    llvm.return
  }
  llvm.func @mbarrier_try_wait_shared_phase(%arg0: !llvm.ptr<3>, %arg1: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1 : !llvm.ptr<3>, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true} : !llvm.ptr<3>, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32 -> i1
    llvm.return
  }
  llvm.func @mbarrier_try_wait_shared_phase_with_timelimit(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i32) {
    %0 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 : !llvm.ptr<3>, i32, i32 -> i1
    %1 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32, i32 -> i1
    %2 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true} : !llvm.ptr<3>, i32, i32 -> i1
    %3 = nvvm.mbarrier.try_wait %arg0, %arg1, %arg2 {relaxed = true, scope = #nvvm.mem_scope<cluster>} : !llvm.ptr<3>, i32, i32 -> i1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_state", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg18: !llvm.ptr, %arg19: i64):
    %28 = "nvvm.mbarrier.try_wait"(%arg18, %arg19) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64) -> i1
    %29 = "nvvm.mbarrier.try_wait"(%arg18, %arg19) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64) -> i1
    %30 = "nvvm.mbarrier.try_wait"(%arg18, %arg19) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64) -> i1
    %31 = "nvvm.mbarrier.try_wait"(%arg18, %arg19) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_state_with_timelimit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg15: !llvm.ptr, %arg16: i64, %arg17: i32):
    %24 = "nvvm.mbarrier.try_wait"(%arg15, %arg16, %arg17) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64, i32) -> i1
    %25 = "nvvm.mbarrier.try_wait"(%arg15, %arg16, %arg17) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64, i32) -> i1
    %26 = "nvvm.mbarrier.try_wait"(%arg15, %arg16, %arg17) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i64, i32) -> i1
    %27 = "nvvm.mbarrier.try_wait"(%arg15, %arg16, %arg17) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i64, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i64)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_shared_state", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg13: !llvm.ptr<3>, %arg14: i64):
    %20 = "nvvm.mbarrier.try_wait"(%arg13, %arg14) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i64) -> i1
    %21 = "nvvm.mbarrier.try_wait"(%arg13, %arg14) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i64) -> i1
    %22 = "nvvm.mbarrier.try_wait"(%arg13, %arg14) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i64) -> i1
    %23 = "nvvm.mbarrier.try_wait"(%arg13, %arg14) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i64) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i64, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_shared_state_with_timelimit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg10: !llvm.ptr<3>, %arg11: i64, %arg12: i32):
    %16 = "nvvm.mbarrier.try_wait"(%arg10, %arg11, %arg12) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i64, i32) -> i1
    %17 = "nvvm.mbarrier.try_wait"(%arg10, %arg11, %arg12) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i64, i32) -> i1
    %18 = "nvvm.mbarrier.try_wait"(%arg10, %arg11, %arg12) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i64, i32) -> i1
    %19 = "nvvm.mbarrier.try_wait"(%arg10, %arg11, %arg12) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i64, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_phase", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr, %arg9: i32):
    %12 = "nvvm.mbarrier.try_wait"(%arg8, %arg9) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i1
    %13 = "nvvm.mbarrier.try_wait"(%arg8, %arg9) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i1
    %14 = "nvvm.mbarrier.try_wait"(%arg8, %arg9) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32) -> i1
    %15 = "nvvm.mbarrier.try_wait"(%arg8, %arg9) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_phase_with_timelimit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: !llvm.ptr, %arg6: i32, %arg7: i32):
    %8 = "nvvm.mbarrier.try_wait"(%arg5, %arg6, %arg7) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32, i32) -> i1
    %9 = "nvvm.mbarrier.try_wait"(%arg5, %arg6, %arg7) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32, i32) -> i1
    %10 = "nvvm.mbarrier.try_wait"(%arg5, %arg6, %arg7) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr, i32, i32) -> i1
    %11 = "nvvm.mbarrier.try_wait"(%arg5, %arg6, %arg7) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr, i32, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_shared_phase", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr<3>, %arg4: i32):
    %4 = "nvvm.mbarrier.try_wait"(%arg3, %arg4) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i1
    %5 = "nvvm.mbarrier.try_wait"(%arg3, %arg4) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i1
    %6 = "nvvm.mbarrier.try_wait"(%arg3, %arg4) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32) -> i1
    %7 = "nvvm.mbarrier.try_wait"(%arg3, %arg4) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_try_wait_shared_phase_with_timelimit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i32):
    %0 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = false, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32, i32) -> i1
    %1 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = false, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32, i32) -> i1
    %2 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = true, scope = #nvvm.mem_scope<cta>}> : (!llvm.ptr<3>, i32, i32) -> i1
    %3 = "nvvm.mbarrier.try_wait"(%arg0, %arg1, %arg2) <{relaxed = true, scope = #nvvm.mem_scope<cluster>}> : (!llvm.ptr<3>, i32, i32) -> i1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_64 {
            input: r#"llvm.func @tensormap_replace_global_address(%addr : !llvm.ptr<1>, %new_val : i64) {
  nvvm.tensormap.replace field = global_address, new_value = %new_val in %addr : !llvm.ptr<1>, i64

  llvm.return
}

llvm.func @tensormap_replace_rank(%addr : !llvm.ptr<1>, %new_val : i32) {
  nvvm.tensormap.replace field = rank, new_value = %new_val in %addr : !llvm.ptr<1>, i32

  llvm.return
}

llvm.func @tensormap_replace_box_dim(%addr : !llvm.ptr<1>, %new_val : i32) {
  nvvm.tensormap.replace field = box_dim[1], new_value = %new_val in %addr : !llvm.ptr<1>, i32

  llvm.return
}

llvm.func @tensormap_replace_global_dim(%addr : !llvm.ptr<1>, %new_val : i32) {
  nvvm.tensormap.replace field = global_dim[1], new_value = %new_val in %addr : !llvm.ptr<1>, i32
  
  llvm.return
}

llvm.func @tensormap_replace_global_stride(%addr : !llvm.ptr<1>, %new_val : i64) {
  nvvm.tensormap.replace field = global_stride[1], new_value = %new_val in %addr : !llvm.ptr<1>, i64

  llvm.return
}

llvm.func @tensormap_replace_element_stride(%addr : !llvm.ptr<1>, %new_val : i32) {
  nvvm.tensormap.replace field = element_stride[1], new_value = %new_val in %addr : !llvm.ptr<1>, i32

  llvm.return
}

llvm.func @tensormap_replace_elemtype(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u8> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u16> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u32> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<s32> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u64> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<s64> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f16> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f32> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f32.ftz> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f64> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<bf16> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<tf32> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<tf32.ftz> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<b4x16> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<b4x16_p64> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<b6x16_p32> in %addr : !llvm.ptr<1>

  llvm.return
}

llvm.func @tensormap_replace_interleave_layout(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = interleave_layout, new_value = #nvvm.tensormap_interleave_layout<no_interleave> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = interleave_layout, new_value = #nvvm.tensormap_interleave_layout<b16> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = interleave_layout, new_value = #nvvm.tensormap_interleave_layout<b32> in %addr : !llvm.ptr<1>

  llvm.return
}

llvm.func @tensormap_replace_swizzle_mode(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<no_swizzling> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b32> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b64> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b128> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b96> in %addr : !llvm.ptr<1>

  llvm.return
}

llvm.func @tensormap_replace_swizzle_atomicity(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b16> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b32> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b32_flip_b8> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b64> in %addr : !llvm.ptr<1>

  llvm.return
}

llvm.func @tensormap_replace_fill_mode(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<zero> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<oob_nan> in %addr : !llvm.ptr<1>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tensormap_replace_global_address(%arg0: !llvm.ptr<1>, %arg1: i64) {
    nvvm.tensormap.replace field = global_address, new_value = %arg1 in %arg0 : !llvm.ptr<1>, i64
    llvm.return
  }
  llvm.func @tensormap_replace_rank(%arg0: !llvm.ptr<1>, %arg1: i32) {
    nvvm.tensormap.replace field = rank, new_value = %arg1 in %arg0 : !llvm.ptr<1>, i32
    llvm.return
  }
  llvm.func @tensormap_replace_box_dim(%arg0: !llvm.ptr<1>, %arg1: i32) {
    nvvm.tensormap.replace field = box_dim[1], new_value = %arg1 in %arg0 : !llvm.ptr<1>, i32
    llvm.return
  }
  llvm.func @tensormap_replace_global_dim(%arg0: !llvm.ptr<1>, %arg1: i32) {
    nvvm.tensormap.replace field = global_dim[1], new_value = %arg1 in %arg0 : !llvm.ptr<1>, i32
    llvm.return
  }
  llvm.func @tensormap_replace_global_stride(%arg0: !llvm.ptr<1>, %arg1: i64) {
    nvvm.tensormap.replace field = global_stride[1], new_value = %arg1 in %arg0 : !llvm.ptr<1>, i64
    llvm.return
  }
  llvm.func @tensormap_replace_element_stride(%arg0: !llvm.ptr<1>, %arg1: i32) {
    nvvm.tensormap.replace field = element_stride[1], new_value = %arg1 in %arg0 : !llvm.ptr<1>, i32
    llvm.return
  }
  llvm.func @tensormap_replace_elemtype(%arg0: !llvm.ptr<1>) {
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u8> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u16> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u32> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<s32> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<u64> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<s64> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f16> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f32> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f32.ftz> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<f64> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<bf16> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<tf32> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<tf32.ftz> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<b4x16> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<b4x16_p64> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_elemtype<b6x16_p32> in %arg0 : !llvm.ptr<1>
    llvm.return
  }
  llvm.func @tensormap_replace_interleave_layout(%arg0: !llvm.ptr<1>) {
    nvvm.tensormap.replace field = interleave_layout, new_value = #nvvm.tensormap_interleave_layout<no_interleave> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = interleave_layout, new_value = #nvvm.tensormap_interleave_layout<b16> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = interleave_layout, new_value = #nvvm.tensormap_interleave_layout<b32> in %arg0 : !llvm.ptr<1>
    llvm.return
  }
  llvm.func @tensormap_replace_swizzle_mode(%arg0: !llvm.ptr<1>) {
    nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<no_swizzling> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b32> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b64> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b128> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_mode<b96> in %arg0 : !llvm.ptr<1>
    llvm.return
  }
  llvm.func @tensormap_replace_swizzle_atomicity(%arg0: !llvm.ptr<1>) {
    nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b16> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b32> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b32_flip_b8> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_swizzle_atomicity<b64> in %arg0 : !llvm.ptr<1>
    llvm.return
  }
  llvm.func @tensormap_replace_fill_mode(%arg0: !llvm.ptr<1>) {
    nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<zero> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<oob_nan> in %arg0 : !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i64)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_global_address", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg15: !llvm.ptr<1>, %arg16: i64):
    "nvvm.tensormap.replace"(%arg15, %arg16) <{field = #nvvm<tensormap_field global_address>}> : (!llvm.ptr<1>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_rank", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg13: !llvm.ptr<1>, %arg14: i32):
    "nvvm.tensormap.replace"(%arg13, %arg14) <{field = #nvvm<tensormap_field rank>}> : (!llvm.ptr<1>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_box_dim", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg11: !llvm.ptr<1>, %arg12: i32):
    "nvvm.tensormap.replace"(%arg11, %arg12) <{field = #nvvm<tensormap_field box_dim>, ord = 1 : i32}> : (!llvm.ptr<1>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_global_dim", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: !llvm.ptr<1>, %arg10: i32):
    "nvvm.tensormap.replace"(%arg9, %arg10) <{field = #nvvm<tensormap_field global_dim>, ord = 1 : i32}> : (!llvm.ptr<1>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i64)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_global_stride", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: !llvm.ptr<1>, %arg8: i64):
    "nvvm.tensormap.replace"(%arg7, %arg8) <{field = #nvvm<tensormap_field global_stride>, ord = 1 : i32}> : (!llvm.ptr<1>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_element_stride", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: !llvm.ptr<1>, %arg6: i32):
    "nvvm.tensormap.replace"(%arg5, %arg6) <{field = #nvvm<tensormap_field element_stride>, ord = 1 : i32}> : (!llvm.ptr<1>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_elemtype", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<1>):
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<u8>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<u16>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<u32>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<s32>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<u64>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<s64>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<f16>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<f32>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<f32.ftz>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<f64>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<bf16>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<tf32>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<tf32.ftz>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<b4x16>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<b4x16_p64>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg4) <{field = #nvvm<tensormap_field elemtype>, new_value_attr = #nvvm.tensormap_elemtype<b6x16_p32>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_interleave_layout", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr<1>):
    "nvvm.tensormap.replace"(%arg3) <{field = #nvvm<tensormap_field interleave_layout>, new_value_attr = #nvvm.tensormap_interleave_layout<no_interleave>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg3) <{field = #nvvm<tensormap_field interleave_layout>, new_value_attr = #nvvm.tensormap_interleave_layout<b16>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg3) <{field = #nvvm<tensormap_field interleave_layout>, new_value_attr = #nvvm.tensormap_interleave_layout<b32>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_swizzle_mode", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<1>):
    "nvvm.tensormap.replace"(%arg2) <{field = #nvvm<tensormap_field swizzle_mode>, new_value_attr = #nvvm.tensormap_swizzle_mode<no_swizzling>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg2) <{field = #nvvm<tensormap_field swizzle_mode>, new_value_attr = #nvvm.tensormap_swizzle_mode<b32>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg2) <{field = #nvvm<tensormap_field swizzle_mode>, new_value_attr = #nvvm.tensormap_swizzle_mode<b64>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg2) <{field = #nvvm<tensormap_field swizzle_mode>, new_value_attr = #nvvm.tensormap_swizzle_mode<b128>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg2) <{field = #nvvm<tensormap_field swizzle_mode>, new_value_attr = #nvvm.tensormap_swizzle_mode<b96>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_swizzle_atomicity", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr<1>):
    "nvvm.tensormap.replace"(%arg1) <{field = #nvvm<tensormap_field swizzle_atomicity>, new_value_attr = #nvvm.tensormap_swizzle_atomicity<b16>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg1) <{field = #nvvm<tensormap_field swizzle_atomicity>, new_value_attr = #nvvm.tensormap_swizzle_atomicity<b32>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg1) <{field = #nvvm<tensormap_field swizzle_atomicity>, new_value_attr = #nvvm.tensormap_swizzle_atomicity<b32_flip_b8>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg1) <{field = #nvvm<tensormap_field swizzle_atomicity>, new_value_attr = #nvvm.tensormap_swizzle_atomicity<b64>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_fill_mode", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    "nvvm.tensormap.replace"(%arg0) <{field = #nvvm<tensormap_field fill_mode>, new_value_attr = #nvvm.tensormap_fill_mode<zero>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg0) <{field = #nvvm<tensormap_field fill_mode>, new_value_attr = #nvvm.tensormap_fill_mode<oob_nan>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_65 {
            input: r#"llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f16(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: vector<2xf16>, %c1: vector<2xf16>,
    %meta: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e4m3>,
       multiplicandBPtxType = #nvvm.mma_type<e4m3>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %res : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f32(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e4m3>,
       multiplicandBPtxType = #nvvm.mma_type<e4m3>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e5m2_f16(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: vector<2xf16>, %c1: vector<2xf16>,
    %meta: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e5m2>,
       multiplicandBPtxType = #nvvm.mma_type<e5m2>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %res : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e5m2_f32(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e5m2>,
       multiplicandBPtxType = #nvvm.mma_type<e5m2>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e3m2_f16(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: vector<2xf16>, %c1: vector<2xf16>,
    %meta: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e3m2>,
       multiplicandBPtxType = #nvvm.mma_type<e3m2>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %res : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e3m2_f32(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e3m2>,
       multiplicandBPtxType = #nvvm.mma_type<e3m2>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m3_f16(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: vector<2xf16>, %c1: vector<2xf16>,
    %meta: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e2m3>,
       multiplicandBPtxType = #nvvm.mma_type<e2m3>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %res : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m3_f32(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e2m3>,
       multiplicandBPtxType = #nvvm.mma_type<e2m3>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m1_f16(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: vector<2xf16>, %c1: vector<2xf16>,
    %meta: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e2m1>,
       multiplicandBPtxType = #nvvm.mma_type<e2m1>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  llvm.return %res : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}

llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m1_f32(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e2m1>,
       multiplicandBPtxType = #nvvm.mma_type<e2m1>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: vector<2xf16>, %arg9: vector<2xf16>, %arg10: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9] sparseMetadata[%arg10] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %1 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e5m2_f16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: vector<2xf16>, %arg9: vector<2xf16>, %arg10: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9] sparseMetadata[%arg10] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e5m2>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %1 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e5m2_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e5m2>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e3m2_f16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: vector<2xf16>, %arg9: vector<2xf16>, %arg10: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9] sparseMetadata[%arg10] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e3m2>, multiplicandBPtxType = #nvvm.mma_type<e3m2>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %1 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e3m2_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e3m2>, multiplicandBPtxType = #nvvm.mma_type<e3m2>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m3_f16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: vector<2xf16>, %arg9: vector<2xf16>, %arg10: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9] sparseMetadata[%arg10] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m3>, multiplicandBPtxType = #nvvm.mma_type<e2m3>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %1 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m3_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m3>, multiplicandBPtxType = #nvvm.mma_type<e2m3>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m1_f16(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: vector<2xf16>, %arg9: vector<2xf16>, %arg10: i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9] sparseMetadata[%arg10] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    llvm.return %1 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
  }
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e2m1_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(vector<2xf16>, vector<2xf16>)> (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e4m3_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg109: i32, %arg110: i32, %arg111: i32, %arg112: i32, %arg113: i32, %arg114: i32, %arg115: i32, %arg116: i32, %arg117: vector<2xf16>, %arg118: vector<2xf16>, %arg119: i32):
    %18 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %19 = "nvvm.mma.sp.sync"(%arg109, %arg110, %arg111, %arg112, %arg113, %arg114, %arg115, %arg116, %arg117, %arg118, %arg119, %18) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, operandSegmentSizes = array<i32: 4, 4, 2, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32, i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%19) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e4m3_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg96: i32, %arg97: i32, %arg98: i32, %arg99: i32, %arg100: i32, %arg101: i32, %arg102: i32, %arg103: i32, %arg104: f32, %arg105: f32, %arg106: f32, %arg107: f32, %arg108: i32):
    %16 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %17 = "nvvm.mma.sp.sync"(%arg96, %arg97, %arg98, %arg99, %arg100, %arg101, %arg102, %arg103, %arg104, %arg105, %arg106, %arg107, %arg108, %16) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%17) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(vector<2xf16>, vector<2xf16>)> (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e5m2_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg85: i32, %arg86: i32, %arg87: i32, %arg88: i32, %arg89: i32, %arg90: i32, %arg91: i32, %arg92: i32, %arg93: vector<2xf16>, %arg94: vector<2xf16>, %arg95: i32):
    %14 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %15 = "nvvm.mma.sp.sync"(%arg85, %arg86, %arg87, %arg88, %arg89, %arg90, %arg91, %arg92, %arg93, %arg94, %arg95, %14) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e5m2>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, operandSegmentSizes = array<i32: 4, 4, 2, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32, i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%15) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e5m2_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg72: i32, %arg73: i32, %arg74: i32, %arg75: i32, %arg76: i32, %arg77: i32, %arg78: i32, %arg79: i32, %arg80: f32, %arg81: f32, %arg82: f32, %arg83: f32, %arg84: i32):
    %12 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %13 = "nvvm.mma.sp.sync"(%arg72, %arg73, %arg74, %arg75, %arg76, %arg77, %arg78, %arg79, %arg80, %arg81, %arg82, %arg83, %arg84, %12) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e5m2>, multiplicandBPtxType = #nvvm.mma_type<e5m2>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%13) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(vector<2xf16>, vector<2xf16>)> (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e3m2_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg61: i32, %arg62: i32, %arg63: i32, %arg64: i32, %arg65: i32, %arg66: i32, %arg67: i32, %arg68: i32, %arg69: vector<2xf16>, %arg70: vector<2xf16>, %arg71: i32):
    %10 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %11 = "nvvm.mma.sp.sync"(%arg61, %arg62, %arg63, %arg64, %arg65, %arg66, %arg67, %arg68, %arg69, %arg70, %arg71, %10) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e3m2>, multiplicandBPtxType = #nvvm.mma_type<e3m2>, operandSegmentSizes = array<i32: 4, 4, 2, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32, i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%11) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e3m2_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg48: i32, %arg49: i32, %arg50: i32, %arg51: i32, %arg52: i32, %arg53: i32, %arg54: i32, %arg55: i32, %arg56: f32, %arg57: f32, %arg58: f32, %arg59: f32, %arg60: i32):
    %8 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %9 = "nvvm.mma.sp.sync"(%arg48, %arg49, %arg50, %arg51, %arg52, %arg53, %arg54, %arg55, %arg56, %arg57, %arg58, %arg59, %arg60, %8) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e3m2>, multiplicandBPtxType = #nvvm.mma_type<e3m2>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%9) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(vector<2xf16>, vector<2xf16>)> (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e2m3_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg37: i32, %arg38: i32, %arg39: i32, %arg40: i32, %arg41: i32, %arg42: i32, %arg43: i32, %arg44: i32, %arg45: vector<2xf16>, %arg46: vector<2xf16>, %arg47: i32):
    %6 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %7 = "nvvm.mma.sp.sync"(%arg37, %arg38, %arg39, %arg40, %arg41, %arg42, %arg43, %arg44, %arg45, %arg46, %arg47, %6) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m3>, multiplicandBPtxType = #nvvm.mma_type<e2m3>, operandSegmentSizes = array<i32: 4, 4, 2, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32, i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%7) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e2m3_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: i32, %arg25: i32, %arg26: i32, %arg27: i32, %arg28: i32, %arg29: i32, %arg30: i32, %arg31: i32, %arg32: f32, %arg33: f32, %arg34: f32, %arg35: f32, %arg36: i32):
    %4 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %5 = "nvvm.mma.sp.sync"(%arg24, %arg25, %arg26, %arg27, %arg28, %arg29, %arg30, %arg31, %arg32, %arg33, %arg34, %arg35, %arg36, %4) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m3>, multiplicandBPtxType = #nvvm.mma_type<e2m3>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%5) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(vector<2xf16>, vector<2xf16>)> (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e2m1_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg13: i32, %arg14: i32, %arg15: i32, %arg16: i32, %arg17: i32, %arg18: i32, %arg19: i32, %arg20: i32, %arg21: vector<2xf16>, %arg22: vector<2xf16>, %arg23: i32):
    %2 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %3 = "nvvm.mma.sp.sync"(%arg13, %arg14, %arg15, %arg16, %arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23, %2) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 4, 4, 2, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, vector<2xf16>, vector<2xf16>, i32, i32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
    "llvm.return"(%3) : (!llvm.struct<(vector<2xf16>, vector<2xf16>)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e2m1_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %0) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_66 {
            input: r#"llvm.func @nvvm_tcgen05_ld_16x64b(%tmemAddr : !llvm.ptr<6>) {

  %ldv1 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<1 x i32>

  %ldv2 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x64b_pack(%tmemAddr : !llvm.ptr<6>) {

  %ldv1 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<1 x i32>

  %ldv2 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x128b(%tmemAddr : !llvm.ptr<6>) {

  %ldv2 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x128b_pack(%tmemAddr : !llvm.ptr<6>) {

  %ldv2 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x256b(%tmemAddr : !llvm.ptr<6>) {

  %ldv4 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x256b_pack(%tmemAddr : !llvm.ptr<6>) {

  %ldv4 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_32x32b(%tmemAddr : !llvm.ptr<6>) {

  %ldv1 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<1 x i32>

  %ldv2 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_32x32b_pack(%tmemAddr : !llvm.ptr<6>) {

  %ldv1 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<1 x i32>

  %ldv2 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr pack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2(%tmemAddr : !llvm.ptr<6>) {

  %halfSplitOffset = llvm.mlir.constant(2:i64) : i64

  %ldv1 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1 x i32>

  %ldv2 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128 x i32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2_pack(%tmemAddr : !llvm.ptr<6>) {

  %halfSplitOffset = llvm.mlir.constant(2:i64) : i64

  %ldv1 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1 x i32>

  %ldv2 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2 x i32>

  %ldv4 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4 x i32>

  %ldv8 = nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8 x i32>

  %ldv16= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16 x i32>

  %ldv32= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32 x i32>

  %ldv64= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64 x i32>

  %ldv128= nvvm.tcgen05.ld %tmemAddr, %halfSplitOffset pack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128 x i32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_16x64b(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<1xi32>
    %1 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<2xi32>
    %2 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<4xi32>
    %3 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<8xi32>
    %4 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<16xi32>
    %5 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<32xi32>
    %6 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<64xi32>
    %7 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x64b_pack(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<1xi32>
    %1 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<2xi32>
    %2 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<4xi32>
    %3 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<8xi32>
    %4 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<16xi32>
    %5 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<32xi32>
    %6 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<64xi32>
    %7 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x128b(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<2xi32>
    %1 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<4xi32>
    %2 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<8xi32>
    %3 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<16xi32>
    %4 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<32xi32>
    %5 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<64xi32>
    %6 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x128b_pack(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<2xi32>
    %1 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<4xi32>
    %2 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<8xi32>
    %3 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<16xi32>
    %4 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<32xi32>
    %5 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<64xi32>
    %6 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x256b(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4xi32>
    %1 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8xi32>
    %2 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16xi32>
    %3 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32xi32>
    %4 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64xi32>
    %5 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x256b_pack(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4xi32>
    %1 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8xi32>
    %2 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16xi32>
    %3 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32xi32>
    %4 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64xi32>
    %5 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_32x32b(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<1xi32>
    %1 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xi32>
    %2 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xi32>
    %3 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xi32>
    %4 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xi32>
    %5 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xi32>
    %6 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xi32>
    %7 = nvvm.tcgen05.ld %arg0 {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_32x32b_pack(%arg0: !llvm.ptr<6>) {
    %0 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<1xi32>
    %1 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xi32>
    %2 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xi32>
    %3 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xi32>
    %4 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xi32>
    %5 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xi32>
    %6 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xi32>
    %7 = nvvm.tcgen05.ld %arg0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(2 : i64) : i64
    %1 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1xi32>
    %2 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xi32>
    %3 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xi32>
    %4 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xi32>
    %5 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xi32>
    %6 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xi32>
    %7 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xi32>
    %8 = nvvm.tcgen05.ld %arg0, %0 {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2_pack(%arg0: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(2 : i64) : i64
    %1 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1xi32>
    %2 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xi32>
    %3 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xi32>
    %4 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xi32>
    %5 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xi32>
    %6 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xi32>
    %7 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xi32>
    %8 = nvvm.tcgen05.ld %arg0, %0 pack {shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x64b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: !llvm.ptr<6>):
    %68 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<1xi32>
    %69 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<2xi32>
    %70 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %71 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %72 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %73 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %74 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %75 = "nvvm.tcgen05.ld"(%arg9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x64b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: !llvm.ptr<6>):
    %60 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<1xi32>
    %61 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<2xi32>
    %62 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %63 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %64 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %65 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %66 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %67 = "nvvm.tcgen05.ld"(%arg8) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x128b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: !llvm.ptr<6>):
    %53 = "nvvm.tcgen05.ld"(%arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<2xi32>
    %54 = "nvvm.tcgen05.ld"(%arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %55 = "nvvm.tcgen05.ld"(%arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %56 = "nvvm.tcgen05.ld"(%arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %57 = "nvvm.tcgen05.ld"(%arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %58 = "nvvm.tcgen05.ld"(%arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %59 = "nvvm.tcgen05.ld"(%arg7) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x128b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg6: !llvm.ptr<6>):
    %46 = "nvvm.tcgen05.ld"(%arg6) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<2xi32>
    %47 = "nvvm.tcgen05.ld"(%arg6) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %48 = "nvvm.tcgen05.ld"(%arg6) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %49 = "nvvm.tcgen05.ld"(%arg6) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %50 = "nvvm.tcgen05.ld"(%arg6) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %51 = "nvvm.tcgen05.ld"(%arg6) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %52 = "nvvm.tcgen05.ld"(%arg6) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x256b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: !llvm.ptr<6>):
    %40 = "nvvm.tcgen05.ld"(%arg5) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %41 = "nvvm.tcgen05.ld"(%arg5) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %42 = "nvvm.tcgen05.ld"(%arg5) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %43 = "nvvm.tcgen05.ld"(%arg5) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %44 = "nvvm.tcgen05.ld"(%arg5) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %45 = "nvvm.tcgen05.ld"(%arg5) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x256b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<6>):
    %34 = "nvvm.tcgen05.ld"(%arg4) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %35 = "nvvm.tcgen05.ld"(%arg4) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %36 = "nvvm.tcgen05.ld"(%arg4) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %37 = "nvvm.tcgen05.ld"(%arg4) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %38 = "nvvm.tcgen05.ld"(%arg4) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %39 = "nvvm.tcgen05.ld"(%arg4) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr<6>):
    %26 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<1xi32>
    %27 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<2xi32>
    %28 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %29 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %30 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %31 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %32 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %33 = "nvvm.tcgen05.ld"(%arg3) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<6>):
    %18 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<1xi32>
    %19 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<2xi32>
    %20 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<4xi32>
    %21 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<8xi32>
    %22 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<16xi32>
    %23 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<32xi32>
    %24 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<64xi32>
    %25 = "nvvm.tcgen05.ld"(%arg2) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> : (!llvm.ptr<6>) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr<6>):
    %9 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %10 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<1xi32>
    %11 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<2xi32>
    %12 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<4xi32>
    %13 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<8xi32>
    %14 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<16xi32>
    %15 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<32xi32>
    %16 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<64xi32>
    %17 = "nvvm.tcgen05.ld"(%arg1, %9) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>):
    %0 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    %1 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<1xi32>
    %2 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<2xi32>
    %3 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<4xi32>
    %4 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<8xi32>
    %5 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<16xi32>
    %6 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<32xi32>
    %7 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<64xi32>
    %8 = "nvvm.tcgen05.ld"(%arg0, %0) <{pack, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> : (!llvm.ptr<6>, i64) -> vector<128xi32>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_67 {
            input: r#"llvm.func @nvvm_tcgen05_ld_16x64b(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv1 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=1:i32 } : vector<1 x i32>

  nvvm.tcgen05.st %tmemAddr, %stv2 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=2:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=4:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=8:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=16:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=32:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=64:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=128:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x64b_pack(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv1 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=1:i32 } : vector<1 x i32>

  nvvm.tcgen05.st %tmemAddr, %stv2 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=2:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=4:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=8:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=16:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=32:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=64:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, num=128:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x128b(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv2 { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=1:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4 { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=2:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=4:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=8:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=16:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=32:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=64:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x128b_pack(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv2 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=1:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=2:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=4:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=8:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=16:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=32:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, num=64:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x256b(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv4 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=1:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=2:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=4:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=8:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=16:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=32:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x256b_pack(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv4 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=1:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=2:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=4:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=8:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=16:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, num=32:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_32x32b(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv1 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=1:i32 } : vector<1 x i32>

  nvvm.tcgen05.st %tmemAddr, %stv2 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=2:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=4:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=8:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=16:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=32:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=64:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=128:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_32x32b_pack(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  nvvm.tcgen05.st %tmemAddr, %stv1 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=1:i32 } : vector<1 x i32>

  nvvm.tcgen05.st %tmemAddr, %stv2 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=2:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=4:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=8:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=16:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=32:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=64:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128 unpack { shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, num=128:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  %offset = llvm.mlir.constant(2:i64) : i64

  nvvm.tcgen05.st %tmemAddr, %stv1, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=1:i32 } : vector<1 x i32>

  nvvm.tcgen05.st %tmemAddr, %stv2, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=2:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=4:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=8:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=16:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=32:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=64:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128, %offset { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=128:i32 } : vector<128xi32>

  llvm.return
}

llvm.func @nvvm_tcgen05_ld_16x32bx2_pack(
  %tmemAddr : !llvm.ptr<6>,
  %stv1     : vector<1 x i32>,
  %stv2     : vector<2xi32>,
  %stv4     : vector<4xi32>,
  %stv8     : vector<8xi32>,
  %stv16    : vector<16xi32>,
  %stv32    : vector<32xi32>,
  %stv64    : vector<64xi32>,
  %stv128   : vector<128xi32>) {

  %offset = llvm.mlir.constant(2:i64) : i64

  nvvm.tcgen05.st %tmemAddr, %stv1, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=1:i32 } : vector<1 x i32>

  nvvm.tcgen05.st %tmemAddr, %stv2, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=2:i32 } : vector<2xi32>

  nvvm.tcgen05.st %tmemAddr, %stv4, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=4:i32 } : vector<4xi32>

  nvvm.tcgen05.st %tmemAddr, %stv8, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=8:i32 } : vector<8xi32>

  nvvm.tcgen05.st %tmemAddr, %stv16, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=16:i32 } : vector<16xi32>

  nvvm.tcgen05.st %tmemAddr, %stv32, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=32:i32 } : vector<32xi32>

  nvvm.tcgen05.st %tmemAddr, %stv64, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=64:i32 } : vector<64xi32>

  nvvm.tcgen05.st %tmemAddr, %stv128, %offset unpack { shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, num=128:i32 } : vector<128xi32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_tcgen05_ld_16x64b(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg1 {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<1xi32>
    nvvm.tcgen05.st %arg0, %arg2 {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3 {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 {num = 128 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x64b_pack(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg1 unpack {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<1xi32>
    nvvm.tcgen05.st %arg0, %arg2 unpack {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3 unpack {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 unpack {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 unpack {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 unpack {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 unpack {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 unpack {num = 128 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x128b(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg2 {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3 {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x128b_pack(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg2 unpack {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3 unpack {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 unpack {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 unpack {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 unpack {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 unpack {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 unpack {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x256b(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg3 {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x256b_pack(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg3 unpack {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 unpack {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 unpack {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 unpack {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 unpack {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 unpack {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_32x32b(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg1 {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<1xi32>
    nvvm.tcgen05.st %arg0, %arg2 {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3 {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 {num = 128 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_32x32b_pack(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    nvvm.tcgen05.st %arg0, %arg1 unpack {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<1xi32>
    nvvm.tcgen05.st %arg0, %arg2 unpack {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3 unpack {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4 unpack {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5 unpack {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6 unpack {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7 unpack {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8 unpack {num = 128 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    %0 = llvm.mlir.constant(2 : i64) : i64
    nvvm.tcgen05.st %arg0, %arg1, %0 {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1xi32>
    nvvm.tcgen05.st %arg0, %arg2, %0 {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3, %0 {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4, %0 {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5, %0 {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6, %0 {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7, %0 {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8, %0 {num = 128 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xi32>
    llvm.return
  }
  llvm.func @nvvm_tcgen05_ld_16x32bx2_pack(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>) {
    %0 = llvm.mlir.constant(2 : i64) : i64
    nvvm.tcgen05.st %arg0, %arg1, %0 unpack {num = 1 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<1xi32>
    nvvm.tcgen05.st %arg0, %arg2, %0 unpack {num = 2 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<2xi32>
    nvvm.tcgen05.st %arg0, %arg3, %0 unpack {num = 4 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<4xi32>
    nvvm.tcgen05.st %arg0, %arg4, %0 unpack {num = 8 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<8xi32>
    nvvm.tcgen05.st %arg0, %arg5, %0 unpack {num = 16 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<16xi32>
    nvvm.tcgen05.st %arg0, %arg6, %0 unpack {num = 32 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<32xi32>
    nvvm.tcgen05.st %arg0, %arg7, %0 unpack {num = 64 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<64xi32>
    nvvm.tcgen05.st %arg0, %arg8, %0 unpack {num = 128 : i32, shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>} : vector<128xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x64b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg81: !llvm.ptr<6>, %arg82: vector<1xi32>, %arg83: vector<2xi32>, %arg84: vector<4xi32>, %arg85: vector<8xi32>, %arg86: vector<16xi32>, %arg87: vector<32xi32>, %arg88: vector<64xi32>, %arg89: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg81, %arg82) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 1 : i32} : (!llvm.ptr<6>, vector<1xi32>) -> ()
    "nvvm.tcgen05.st"(%arg81, %arg83) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 2 : i32} : (!llvm.ptr<6>, vector<2xi32>) -> ()
    "nvvm.tcgen05.st"(%arg81, %arg84) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 4 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg81, %arg85) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 8 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg81, %arg86) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 16 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg81, %arg87) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 32 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg81, %arg88) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 64 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg81, %arg89) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>}> {num = 128 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x64b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg72: !llvm.ptr<6>, %arg73: vector<1xi32>, %arg74: vector<2xi32>, %arg75: vector<4xi32>, %arg76: vector<8xi32>, %arg77: vector<16xi32>, %arg78: vector<32xi32>, %arg79: vector<64xi32>, %arg80: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg72, %arg73) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 1 : i32} : (!llvm.ptr<6>, vector<1xi32>) -> ()
    "nvvm.tcgen05.st"(%arg72, %arg74) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 2 : i32} : (!llvm.ptr<6>, vector<2xi32>) -> ()
    "nvvm.tcgen05.st"(%arg72, %arg75) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 4 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg72, %arg76) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 8 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg72, %arg77) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 16 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg72, %arg78) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 32 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg72, %arg79) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 64 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg72, %arg80) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x64b>, unpack}> {num = 128 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x128b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg63: !llvm.ptr<6>, %arg64: vector<1xi32>, %arg65: vector<2xi32>, %arg66: vector<4xi32>, %arg67: vector<8xi32>, %arg68: vector<16xi32>, %arg69: vector<32xi32>, %arg70: vector<64xi32>, %arg71: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg63, %arg65) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> {num = 1 : i32} : (!llvm.ptr<6>, vector<2xi32>) -> ()
    "nvvm.tcgen05.st"(%arg63, %arg66) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> {num = 2 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg63, %arg67) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> {num = 4 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg63, %arg68) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> {num = 8 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg63, %arg69) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> {num = 16 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg63, %arg70) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> {num = 32 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg63, %arg71) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>}> {num = 64 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x128b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg54: !llvm.ptr<6>, %arg55: vector<1xi32>, %arg56: vector<2xi32>, %arg57: vector<4xi32>, %arg58: vector<8xi32>, %arg59: vector<16xi32>, %arg60: vector<32xi32>, %arg61: vector<64xi32>, %arg62: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg54, %arg56) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, unpack}> {num = 1 : i32} : (!llvm.ptr<6>, vector<2xi32>) -> ()
    "nvvm.tcgen05.st"(%arg54, %arg57) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, unpack}> {num = 2 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg54, %arg58) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, unpack}> {num = 4 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg54, %arg59) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, unpack}> {num = 8 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg54, %arg60) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, unpack}> {num = 16 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg54, %arg61) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, unpack}> {num = 32 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg54, %arg62) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x128b>, unpack}> {num = 64 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x256b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg45: !llvm.ptr<6>, %arg46: vector<1xi32>, %arg47: vector<2xi32>, %arg48: vector<4xi32>, %arg49: vector<8xi32>, %arg50: vector<16xi32>, %arg51: vector<32xi32>, %arg52: vector<64xi32>, %arg53: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg45, %arg48) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 1 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg45, %arg49) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 2 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg45, %arg50) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 4 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg45, %arg51) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 8 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg45, %arg52) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 16 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg45, %arg53) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>}> {num = 32 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x256b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg36: !llvm.ptr<6>, %arg37: vector<1xi32>, %arg38: vector<2xi32>, %arg39: vector<4xi32>, %arg40: vector<8xi32>, %arg41: vector<16xi32>, %arg42: vector<32xi32>, %arg43: vector<64xi32>, %arg44: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg36, %arg39) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, unpack}> {num = 1 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg36, %arg40) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, unpack}> {num = 2 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg36, %arg41) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, unpack}> {num = 4 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg36, %arg42) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, unpack}> {num = 8 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg36, %arg43) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, unpack}> {num = 16 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg36, %arg44) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x256b>, unpack}> {num = 32 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg27: !llvm.ptr<6>, %arg28: vector<1xi32>, %arg29: vector<2xi32>, %arg30: vector<4xi32>, %arg31: vector<8xi32>, %arg32: vector<16xi32>, %arg33: vector<32xi32>, %arg34: vector<64xi32>, %arg35: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg27, %arg28) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 1 : i32} : (!llvm.ptr<6>, vector<1xi32>) -> ()
    "nvvm.tcgen05.st"(%arg27, %arg29) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 2 : i32} : (!llvm.ptr<6>, vector<2xi32>) -> ()
    "nvvm.tcgen05.st"(%arg27, %arg30) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 4 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg27, %arg31) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 8 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg27, %arg32) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 16 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg27, %arg33) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 32 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg27, %arg34) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 64 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg27, %arg35) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>}> {num = 128 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_32x32b_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg18: !llvm.ptr<6>, %arg19: vector<1xi32>, %arg20: vector<2xi32>, %arg21: vector<4xi32>, %arg22: vector<8xi32>, %arg23: vector<16xi32>, %arg24: vector<32xi32>, %arg25: vector<64xi32>, %arg26: vector<128xi32>):
    "nvvm.tcgen05.st"(%arg18, %arg19) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 1 : i32} : (!llvm.ptr<6>, vector<1xi32>) -> ()
    "nvvm.tcgen05.st"(%arg18, %arg20) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 2 : i32} : (!llvm.ptr<6>, vector<2xi32>) -> ()
    "nvvm.tcgen05.st"(%arg18, %arg21) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 4 : i32} : (!llvm.ptr<6>, vector<4xi32>) -> ()
    "nvvm.tcgen05.st"(%arg18, %arg22) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 8 : i32} : (!llvm.ptr<6>, vector<8xi32>) -> ()
    "nvvm.tcgen05.st"(%arg18, %arg23) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 16 : i32} : (!llvm.ptr<6>, vector<16xi32>) -> ()
    "nvvm.tcgen05.st"(%arg18, %arg24) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 32 : i32} : (!llvm.ptr<6>, vector<32xi32>) -> ()
    "nvvm.tcgen05.st"(%arg18, %arg25) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 64 : i32} : (!llvm.ptr<6>, vector<64xi32>) -> ()
    "nvvm.tcgen05.st"(%arg18, %arg26) <{shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>, unpack}> {num = 128 : i32} : (!llvm.ptr<6>, vector<128xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: !llvm.ptr<6>, %arg10: vector<1xi32>, %arg11: vector<2xi32>, %arg12: vector<4xi32>, %arg13: vector<8xi32>, %arg14: vector<16xi32>, %arg15: vector<32xi32>, %arg16: vector<64xi32>, %arg17: vector<128xi32>):
    %1 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    "nvvm.tcgen05.st"(%arg9, %arg10, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 1 : i32} : (!llvm.ptr<6>, vector<1xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg9, %arg11, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 2 : i32} : (!llvm.ptr<6>, vector<2xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg9, %arg12, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 4 : i32} : (!llvm.ptr<6>, vector<4xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg9, %arg13, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 8 : i32} : (!llvm.ptr<6>, vector<8xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg9, %arg14, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 16 : i32} : (!llvm.ptr<6>, vector<16xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg9, %arg15, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 32 : i32} : (!llvm.ptr<6>, vector<32xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg9, %arg16, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 64 : i32} : (!llvm.ptr<6>, vector<64xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg9, %arg17, %1) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>}> {num = 128 : i32} : (!llvm.ptr<6>, vector<128xi32>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, vector<1xi32>, vector<2xi32>, vector<4xi32>, vector<8xi32>, vector<16xi32>, vector<32xi32>, vector<64xi32>, vector<128xi32>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_ld_16x32bx2_pack", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: vector<1xi32>, %arg2: vector<2xi32>, %arg3: vector<4xi32>, %arg4: vector<8xi32>, %arg5: vector<16xi32>, %arg6: vector<32xi32>, %arg7: vector<64xi32>, %arg8: vector<128xi32>):
    %0 = "llvm.mlir.constant"() <{value = 2 : i64}> : () -> i64
    "nvvm.tcgen05.st"(%arg0, %arg1, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 1 : i32} : (!llvm.ptr<6>, vector<1xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg2, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 2 : i32} : (!llvm.ptr<6>, vector<2xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg3, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 4 : i32} : (!llvm.ptr<6>, vector<4xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg4, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 8 : i32} : (!llvm.ptr<6>, vector<8xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg5, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 16 : i32} : (!llvm.ptr<6>, vector<16xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg6, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 32 : i32} : (!llvm.ptr<6>, vector<32xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg7, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 64 : i32} : (!llvm.ptr<6>, vector<64xi32>, i64) -> ()
    "nvvm.tcgen05.st"(%arg0, %arg8, %0) <{shape = #nvvm.tcgen05_ldst_shape<shape_16x32bx2>, unpack}> {num = 128 : i32} : (!llvm.ptr<6>, vector<128xi32>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvvm_dialect_cover_68 {
            input: r#"llvm.func @nvvm_special_regs() -> i32 {
  %1 = nvvm.read.ptx.sreg.tid.x : i32
  %2 = nvvm.read.ptx.sreg.tid.y : i32
  %3 = nvvm.read.ptx.sreg.tid.z : i32
  %4 = nvvm.read.ptx.sreg.ntid.x : i32
  %5 = nvvm.read.ptx.sreg.ntid.y : i32
  %6 = nvvm.read.ptx.sreg.ntid.z : i32
  %7 = nvvm.read.ptx.sreg.ctaid.x : i32
  %8 = nvvm.read.ptx.sreg.ctaid.y : i32
  %9 = nvvm.read.ptx.sreg.ctaid.z : i32
  %10 = nvvm.read.ptx.sreg.nctaid.x : i32
  %11 = nvvm.read.ptx.sreg.nctaid.y : i32
  %12 = nvvm.read.ptx.sreg.nctaid.z : i32
  %13 = nvvm.read.ptx.sreg.warpsize : i32
  %14 = nvvm.read.ptx.sreg.laneid : i32
  %15 = nvvm.read.ptx.sreg.clusterid.x : i32
  %16 = nvvm.read.ptx.sreg.clusterid.y : i32
  %17 = nvvm.read.ptx.sreg.clusterid.z : i32
  %18 = nvvm.read.ptx.sreg.nclusterid.x : i32
  %19 = nvvm.read.ptx.sreg.nclusterid.y : i32
  %20 = nvvm.read.ptx.sreg.nclusterid.z : i32
  %21 = nvvm.read.ptx.sreg.cluster.ctaid.x : i32
  %22 = nvvm.read.ptx.sreg.cluster.ctaid.y : i32
  %23 = nvvm.read.ptx.sreg.cluster.ctaid.z : i32
  %24 = nvvm.read.ptx.sreg.cluster.nctaid.x : i32
  %25 = nvvm.read.ptx.sreg.cluster.nctaid.y : i32
  %26 = nvvm.read.ptx.sreg.cluster.nctaid.z : i32
  %27 = nvvm.read.ptx.sreg.cluster.ctarank : i32
  %28 = nvvm.read.ptx.sreg.cluster.nctarank : i32
  %29 = nvvm.read.ptx.sreg.clock : i32
  %30 = nvvm.read.ptx.sreg.clock64 : i64
  %31 = nvvm.read.ptx.sreg.globaltimer : i64
  %32 = nvvm.read.ptx.sreg.globaltimer.lo : i32
  %33 = nvvm.read.ptx.sreg.tid.x range <i32, 0, 64> : i32
  %34 = nvvm.read.ptx.sreg.warpid : i32
  %35 = nvvm.read.ptx.sreg.nwarpid : i32
  %36 = nvvm.read.ptx.sreg.smid : i32
  %37 = nvvm.read.ptx.sreg.nsmid : i32
  %38 = nvvm.read.ptx.sreg.gridid : i32
  %39 = nvvm.read.ptx.sreg.envreg0 : i32
  %40 = nvvm.read.ptx.sreg.envreg1 : i32
  %41 = nvvm.read.ptx.sreg.envreg2 : i32
  %42 = nvvm.read.ptx.sreg.envreg3 : i32
  %43 = nvvm.read.ptx.sreg.envreg4 : i32
  %44 = nvvm.read.ptx.sreg.envreg5 : i32
  %45 = nvvm.read.ptx.sreg.envreg6 : i32
  %46 = nvvm.read.ptx.sreg.envreg7 : i32
  %47 = nvvm.read.ptx.sreg.envreg8 : i32
  %48 = nvvm.read.ptx.sreg.envreg9 : i32
  %49 = nvvm.read.ptx.sreg.envreg10 : i32
  %50 = nvvm.read.ptx.sreg.envreg11 : i32
  %51 = nvvm.read.ptx.sreg.envreg12 : i32
  %52 = nvvm.read.ptx.sreg.envreg13 : i32
  %53 = nvvm.read.ptx.sreg.envreg14 : i32
  %54 = nvvm.read.ptx.sreg.envreg15 : i32
  %55 = nvvm.read.ptx.sreg.envreg16 : i32
  %56 = nvvm.read.ptx.sreg.envreg17 : i32
  %57 = nvvm.read.ptx.sreg.envreg18 : i32
  %58 = nvvm.read.ptx.sreg.envreg19 : i32
  %59 = nvvm.read.ptx.sreg.envreg20 : i32
  %60 = nvvm.read.ptx.sreg.envreg21 : i32
  %61 = nvvm.read.ptx.sreg.envreg22 : i32
  %62 = nvvm.read.ptx.sreg.envreg23 : i32
  %63 = nvvm.read.ptx.sreg.envreg24 : i32
  %64 = nvvm.read.ptx.sreg.envreg25 : i32
  %65 = nvvm.read.ptx.sreg.envreg26 : i32
  %66 = nvvm.read.ptx.sreg.envreg27 : i32
  %67 = nvvm.read.ptx.sreg.envreg28 : i32
  %68 = nvvm.read.ptx.sreg.envreg29 : i32
  %69 = nvvm.read.ptx.sreg.envreg30 : i32
  %70 = nvvm.read.ptx.sreg.envreg31 : i32
  %71 = nvvm.read.ptx.sreg.lanemask.eq : i32
  %72 = nvvm.read.ptx.sreg.lanemask.le : i32
  %73 = nvvm.read.ptx.sreg.lanemask.lt : i32
  %74 = nvvm.read.ptx.sreg.lanemask.ge : i32
  %75 = nvvm.read.ptx.sreg.lanemask.gt : i32
  %76 = nvvm.read.ptx.sreg.tid.x range <i32, 0, 0> : i32
  %77 = nvvm.read.ptx.sreg.tid.x range <i32, 4294967295, 4294967295> : i32
  %78 = nvvm.read.ptx.sreg.total.smem.size : i32
  %79 = nvvm.read.ptx.sreg.dynamic.smem.size : i32
  %80 = nvvm.read.ptx.sreg.aggr.smem.size : i32
  llvm.return %1 : i32
}

llvm.func @nvvm_tcgen05_mma_sp_scale_d_imm_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1, %spmetadata: !llvm.ptr<6>) {

  %scale_d_imm = llvm.mlir.constant(0:i64) : i64

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  nvvm.tcgen05.mma.sp %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d, %spmetadata scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)

  llvm.return
}

llvm.func @nvvm_wmma_store_d_f64(%arg0: !llvm.ptr, %arg1 : i32, %arg2 : f64, %arg3 : f64) {
  nvvm.wmma.store %arg0, %arg1, %arg2, %arg3
    {eltype = #nvvm.mma_type<f64>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32}
    : !llvm.ptr, f64, f64
  llvm.return
}

llvm.func @nvvm_mxf4_blockscale_mma(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %scaleA0: i32, %scaleA1: i16, %scaleA2: i16,
    %scaleB0: i32, %scaleB1: i16, %scaleB2: i16) -> !llvm.struct<(f32, f32, f32, f32)> {
  %res = nvvm.mma.block_scale
      A[%a0, %a1, %a2, %a3]
      B[%b0, %b1]
      C[%c0, %c1, %c2, %c3]
      scaleA[%scaleA0, %scaleA1, %scaleA2]
      scaleB[%scaleB0, %scaleB1, %scaleB2]
      {blockScaleFormat = #nvvm.block_scale_format<ue8m0>,
       kind = #nvvm.block_scale_kind<mxf4>,
       multiplicandAPtxType = #nvvm.mma_type<e2m1>,
       multiplicandBPtxType = #nvvm.mma_type<e2m1>,
       scaleVecSize = #nvvm.scale_vec_size<x2>,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}

llvm.func @nvvm_mxf4_sp_blockscale_mma(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32,
    %scaleA0: i32, %scaleA1: i16, %scaleA2: i16,
    %scaleB0: i32, %scaleB1: i16, %scaleB2: i16) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.block_scale
      A[%a0, %a1, %a2, %a3]
      B[%b0, %b1, %b2, %b3]
      C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta]
      selector[%sel]
      scaleA[%scaleA0, %scaleA1, %scaleA2]
      scaleB[%scaleB0, %scaleB1, %scaleB2]
      {blockScaleFormat = #nvvm.block_scale_format<ue8m0>,
       kind = #nvvm.block_scale_kind<mxf4>,
       multiplicandAPtxType = #nvvm.mma_type<e2m1>,
       multiplicandBPtxType = #nvvm.mma_type<e2m1>,
       orderedMetadata,
       scaleVecSize = #nvvm.scale_vec_size<x2>,
       shape = #nvvm.shape<m = 16, n = 8, k = 128>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}

llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
  nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32
  nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32
  nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : !llvm.ptr<3>, i32
  nvvm.stmatrix %arg0, %r1, %r2 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32, i32
  nvvm.stmatrix %arg0, %r1, %r2 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32, i32
  nvvm.stmatrix %arg0, %r1, %r2 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : !llvm.ptr<3>, i32, i32
  nvvm.stmatrix %arg0, %r1, %r2, %r3, %r4 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32, i32, i32, i32
  nvvm.stmatrix %arg0, %r1, %r2, %r3, %r4 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32, i32, i32, i32
  nvvm.stmatrix %arg0, %r1, %r2, %r3, %r4 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : !llvm.ptr<3>, i32, i32, i32, i32
  llvm.return
}

llvm.func @nvvm_tcgen05_mma_scale_d_imm_cta_1(%d_tmem : !llvm.ptr<6>, %a_desc: i64, %adesc: i64, %b_desc: i64, %idesc: i32, %enable_input_d: i1) {

  %scale_d_imm = llvm.mlir.constant(0:i64) : i64

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<fill>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<f16>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  nvvm.tcgen05.mma %d_tmem, %a_desc, %b_desc, %idesc, %enable_input_d scale = %scale_d_imm
  {kind = #nvvm.tcgen05_mma_kind<tf32>, ctaGroup = #nvvm.cta_group<cta_1>, collectorOp = #nvvm.tcgen05_mma_collectorop<use>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)

  llvm.return
}

llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
  %l1 = nvvm.ldmatrix %arg0 {num = 1: i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> i32
  %l2 = nvvm.ldmatrix %arg0 {num = 2 : i32, layout = #nvvm.mma_layout<row>, shape =#nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
  %l4 = nvvm.ldmatrix %arg0 {num = 4 : i32, layout = #nvvm.mma_layout<row>, shape =#nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>

  %l1t = nvvm.ldmatrix %arg0 {num = 1: i32, layout = #nvvm.mma_layout<col>, shape =#nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> i32
  %l2t = nvvm.ldmatrix %arg0 {num = 2 : i32, layout = #nvvm.mma_layout<col>, shape =#nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
  %l4t = nvvm.ldmatrix %arg0 {num = 4 : i32, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>

  %m8n16_b6_l1 = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<row>, shape =#nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>} : (!llvm.ptr<3>) -> i32
  %m8n16_b6_l2 = nvvm.ldmatrix %arg0 {num = 2: i32, layout = #nvvm.mma_layout<row>, shape =#nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
  %m8n16_b6_l4 = nvvm.ldmatrix %arg0{num = 4 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>,eltType =#nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>

  %m8n16_b4_l1 = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<row>, shape =#nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> i32
  %m8n16_b4_l2 = nvvm.ldmatrix %arg0 {num = 2 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
  %m8n16_b4_l4 = nvvm.ldmatrix %arg0 {num = 4 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>

  %m16n16_l1t = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<col>, shape =#nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
  %m16n16_l2t = nvvm.ldmatrix %arg0{num = 2 : i32, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>,eltType =#nvvm.ld_st_matrix_elt_type<b8>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>

  %m16n16_b6_l1t = nvvm.ldmatrix %arg0 {num = 1: i32, layout = #nvvm.mma_layout<col>, shape =#nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
  %m16n16_b6_l2t = nvvm.ldmatrix %arg0 {num = 2 : i32, layout = #nvvm.mma_layout<col>, shape =#nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>

  %m16n16_b4_l1t = nvvm.ldmatrix %arg0 {num = 1: i32, layout = #nvvm.mma_layout<col>, shape =#nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
  %m16n16_b4_l2t = nvvm.ldmatrix %arg0 {num = 2 : i32, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>,eltType =#nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @nvvm_special_regs() -> i32 {
    %0 = nvvm.read.ptx.sreg.tid.x : i32
    %1 = nvvm.read.ptx.sreg.tid.y : i32
    %2 = nvvm.read.ptx.sreg.tid.z : i32
    %3 = nvvm.read.ptx.sreg.ntid.x : i32
    %4 = nvvm.read.ptx.sreg.ntid.y : i32
    %5 = nvvm.read.ptx.sreg.ntid.z : i32
    %6 = nvvm.read.ptx.sreg.ctaid.x : i32
    %7 = nvvm.read.ptx.sreg.ctaid.y : i32
    %8 = nvvm.read.ptx.sreg.ctaid.z : i32
    %9 = nvvm.read.ptx.sreg.nctaid.x : i32
    %10 = nvvm.read.ptx.sreg.nctaid.y : i32
    %11 = nvvm.read.ptx.sreg.nctaid.z : i32
    %12 = nvvm.read.ptx.sreg.warpsize : i32
    %13 = nvvm.read.ptx.sreg.laneid : i32
    %14 = nvvm.read.ptx.sreg.clusterid.x : i32
    %15 = nvvm.read.ptx.sreg.clusterid.y : i32
    %16 = nvvm.read.ptx.sreg.clusterid.z : i32
    %17 = nvvm.read.ptx.sreg.nclusterid.x : i32
    %18 = nvvm.read.ptx.sreg.nclusterid.y : i32
    %19 = nvvm.read.ptx.sreg.nclusterid.z : i32
    %20 = nvvm.read.ptx.sreg.cluster.ctaid.x : i32
    %21 = nvvm.read.ptx.sreg.cluster.ctaid.y : i32
    %22 = nvvm.read.ptx.sreg.cluster.ctaid.z : i32
    %23 = nvvm.read.ptx.sreg.cluster.nctaid.x : i32
    %24 = nvvm.read.ptx.sreg.cluster.nctaid.y : i32
    %25 = nvvm.read.ptx.sreg.cluster.nctaid.z : i32
    %26 = nvvm.read.ptx.sreg.cluster.ctarank : i32
    %27 = nvvm.read.ptx.sreg.cluster.nctarank : i32
    %28 = nvvm.read.ptx.sreg.clock : i32
    %29 = nvvm.read.ptx.sreg.clock64 : i64
    %30 = nvvm.read.ptx.sreg.globaltimer : i64
    %31 = nvvm.read.ptx.sreg.globaltimer.lo : i32
    %32 = nvvm.read.ptx.sreg.tid.x range <i32, 0, 64> : i32
    %33 = nvvm.read.ptx.sreg.warpid : i32
    %34 = nvvm.read.ptx.sreg.nwarpid : i32
    %35 = nvvm.read.ptx.sreg.smid : i32
    %36 = nvvm.read.ptx.sreg.nsmid : i32
    %37 = nvvm.read.ptx.sreg.gridid : i32
    %38 = nvvm.read.ptx.sreg.envreg0 : i32
    %39 = nvvm.read.ptx.sreg.envreg1 : i32
    %40 = nvvm.read.ptx.sreg.envreg2 : i32
    %41 = nvvm.read.ptx.sreg.envreg3 : i32
    %42 = nvvm.read.ptx.sreg.envreg4 : i32
    %43 = nvvm.read.ptx.sreg.envreg5 : i32
    %44 = nvvm.read.ptx.sreg.envreg6 : i32
    %45 = nvvm.read.ptx.sreg.envreg7 : i32
    %46 = nvvm.read.ptx.sreg.envreg8 : i32
    %47 = nvvm.read.ptx.sreg.envreg9 : i32
    %48 = nvvm.read.ptx.sreg.envreg10 : i32
    %49 = nvvm.read.ptx.sreg.envreg11 : i32
    %50 = nvvm.read.ptx.sreg.envreg12 : i32
    %51 = nvvm.read.ptx.sreg.envreg13 : i32
    %52 = nvvm.read.ptx.sreg.envreg14 : i32
    %53 = nvvm.read.ptx.sreg.envreg15 : i32
    %54 = nvvm.read.ptx.sreg.envreg16 : i32
    %55 = nvvm.read.ptx.sreg.envreg17 : i32
    %56 = nvvm.read.ptx.sreg.envreg18 : i32
    %57 = nvvm.read.ptx.sreg.envreg19 : i32
    %58 = nvvm.read.ptx.sreg.envreg20 : i32
    %59 = nvvm.read.ptx.sreg.envreg21 : i32
    %60 = nvvm.read.ptx.sreg.envreg22 : i32
    %61 = nvvm.read.ptx.sreg.envreg23 : i32
    %62 = nvvm.read.ptx.sreg.envreg24 : i32
    %63 = nvvm.read.ptx.sreg.envreg25 : i32
    %64 = nvvm.read.ptx.sreg.envreg26 : i32
    %65 = nvvm.read.ptx.sreg.envreg27 : i32
    %66 = nvvm.read.ptx.sreg.envreg28 : i32
    %67 = nvvm.read.ptx.sreg.envreg29 : i32
    %68 = nvvm.read.ptx.sreg.envreg30 : i32
    %69 = nvvm.read.ptx.sreg.envreg31 : i32
    %70 = nvvm.read.ptx.sreg.lanemask.eq : i32
    %71 = nvvm.read.ptx.sreg.lanemask.le : i32
    %72 = nvvm.read.ptx.sreg.lanemask.lt : i32
    %73 = nvvm.read.ptx.sreg.lanemask.ge : i32
    %74 = nvvm.read.ptx.sreg.lanemask.gt : i32
    %75 = nvvm.read.ptx.sreg.tid.x range <i32, 0, 0> : i32
    %76 = nvvm.read.ptx.sreg.tid.x range <i32, -1, -1> : i32
    %77 = nvvm.read.ptx.sreg.total.smem.size : i32
    %78 = nvvm.read.ptx.sreg.dynamic.smem.size : i32
    %79 = nvvm.read.ptx.sreg.aggr.smem.size : i32
    llvm.return %0 : i32
  }
  llvm.func @nvvm_tcgen05_mma_sp_scale_d_imm_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1, %arg6: !llvm.ptr<6>) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    nvvm.tcgen05.mma.sp %arg0, %arg1, %arg3, %arg4, %arg5, %arg6 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64)
    llvm.return
  }
  llvm.func @nvvm_wmma_store_d_f64(%arg0: !llvm.ptr, %arg1: i32, %arg2: f64, %arg3: f64) {
    nvvm.wmma.store %arg0, %arg1, %arg2, %arg3 {eltype = #nvvm.mma_type<f64>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32} : !llvm.ptr, f64, f64
    llvm.return
  }
  llvm.func @nvvm_mxf4_blockscale_mma(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: f32, %arg7: f32, %arg8: f32, %arg9: f32, %arg10: i32, %arg11: i16, %arg12: i16, %arg13: i32, %arg14: i16, %arg15: i16) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = nvvm.mma.block_scale A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5] C[%arg6, %arg7, %arg8, %arg9] scaleA[%arg10, %arg11, %arg12] scaleB[%arg13, %arg14, %arg15] {blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
  }
  llvm.func @nvvm_mxf4_sp_blockscale_mma(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32, %arg13: i32, %arg14: i16, %arg15: i16, %arg16: i32, %arg17: i16, %arg18: i16) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.block_scale A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] scaleA[%arg13, %arg14, %arg15] scaleB[%arg16, %arg17, %arg18] {blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, orderedMetadata, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 128>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
  llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) {
    nvvm.stmatrix %arg0, %arg1 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : !llvm.ptr<3>, i32
    nvvm.stmatrix %arg0, %arg1 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : !llvm.ptr<3>, i32
    nvvm.stmatrix %arg0, %arg1 {eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>} : !llvm.ptr<3>, i32
    nvvm.stmatrix %arg0, %arg1, %arg2 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : !llvm.ptr<3>, i32, i32
    nvvm.stmatrix %arg0, %arg1, %arg2 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : !llvm.ptr<3>, i32, i32
    nvvm.stmatrix %arg0, %arg1, %arg2 {eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>} : !llvm.ptr<3>, i32, i32
    nvvm.stmatrix %arg0, %arg1, %arg2, %arg3, %arg4 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : !llvm.ptr<3>, i32, i32, i32, i32
    nvvm.stmatrix %arg0, %arg1, %arg2, %arg3, %arg4 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : !llvm.ptr<3>, i32, i32, i32, i32
    nvvm.stmatrix %arg0, %arg1, %arg2, %arg3, %arg4 {eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>} : !llvm.ptr<3>, i32, i32, i32, i32
    llvm.return
  }
  llvm.func @nvvm_tcgen05_mma_scale_d_imm_cta_1(%arg0: !llvm.ptr<6>, %arg1: i64, %arg2: i64, %arg3: i64, %arg4: i32, %arg5: i1) {
    %0 = llvm.mlir.constant(0 : i64) : i64
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    nvvm.tcgen05.mma %arg0, %arg1, %arg3, %arg4, %arg5 scale = %0 {collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>} : (!llvm.ptr<6>, i64, i64, i32, i1, i64)
    llvm.return
  }
  llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
    %0 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : (!llvm.ptr<3>) -> i32
    %1 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %2 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %3 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : (!llvm.ptr<3>) -> i32
    %4 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %5 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %6 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<row>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>} : (!llvm.ptr<3>) -> i32
    %7 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<row>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %8 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<row>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %9 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<row>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>} : (!llvm.ptr<3>) -> i32
    %10 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<row>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %11 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<row>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %12 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %13 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %14 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %15 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %16 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %17 = nvvm.ldmatrix %arg0 {eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "nvvm_special_regs", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %23 = "nvvm.read.ptx.sreg.tid.x"() : () -> i32
    %24 = "nvvm.read.ptx.sreg.tid.y"() : () -> i32
    %25 = "nvvm.read.ptx.sreg.tid.z"() : () -> i32
    %26 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    %27 = "nvvm.read.ptx.sreg.ntid.y"() : () -> i32
    %28 = "nvvm.read.ptx.sreg.ntid.z"() : () -> i32
    %29 = "nvvm.read.ptx.sreg.ctaid.x"() : () -> i32
    %30 = "nvvm.read.ptx.sreg.ctaid.y"() : () -> i32
    %31 = "nvvm.read.ptx.sreg.ctaid.z"() : () -> i32
    %32 = "nvvm.read.ptx.sreg.nctaid.x"() : () -> i32
    %33 = "nvvm.read.ptx.sreg.nctaid.y"() : () -> i32
    %34 = "nvvm.read.ptx.sreg.nctaid.z"() : () -> i32
    %35 = "nvvm.read.ptx.sreg.warpsize"() : () -> i32
    %36 = "nvvm.read.ptx.sreg.laneid"() : () -> i32
    %37 = "nvvm.read.ptx.sreg.clusterid.x"() : () -> i32
    %38 = "nvvm.read.ptx.sreg.clusterid.y"() : () -> i32
    %39 = "nvvm.read.ptx.sreg.clusterid.z"() : () -> i32
    %40 = "nvvm.read.ptx.sreg.nclusterid.x"() : () -> i32
    %41 = "nvvm.read.ptx.sreg.nclusterid.y"() : () -> i32
    %42 = "nvvm.read.ptx.sreg.nclusterid.z"() : () -> i32
    %43 = "nvvm.read.ptx.sreg.cluster.ctaid.x"() : () -> i32
    %44 = "nvvm.read.ptx.sreg.cluster.ctaid.y"() : () -> i32
    %45 = "nvvm.read.ptx.sreg.cluster.ctaid.z"() : () -> i32
    %46 = "nvvm.read.ptx.sreg.cluster.nctaid.x"() : () -> i32
    %47 = "nvvm.read.ptx.sreg.cluster.nctaid.y"() : () -> i32
    %48 = "nvvm.read.ptx.sreg.cluster.nctaid.z"() : () -> i32
    %49 = "nvvm.read.ptx.sreg.cluster.ctarank"() : () -> i32
    %50 = "nvvm.read.ptx.sreg.cluster.nctarank"() : () -> i32
    %51 = "nvvm.read.ptx.sreg.clock"() : () -> i32
    %52 = "nvvm.read.ptx.sreg.clock64"() : () -> i64
    %53 = "nvvm.read.ptx.sreg.globaltimer"() : () -> i64
    %54 = "nvvm.read.ptx.sreg.globaltimer.lo"() : () -> i32
    %55 = "nvvm.read.ptx.sreg.tid.x"() <{range = #llvm.constant_range<i32, 0, 64>}> : () -> i32
    %56 = "nvvm.read.ptx.sreg.warpid"() : () -> i32
    %57 = "nvvm.read.ptx.sreg.nwarpid"() : () -> i32
    %58 = "nvvm.read.ptx.sreg.smid"() : () -> i32
    %59 = "nvvm.read.ptx.sreg.nsmid"() : () -> i32
    %60 = "nvvm.read.ptx.sreg.gridid"() : () -> i32
    %61 = "nvvm.read.ptx.sreg.envreg0"() : () -> i32
    %62 = "nvvm.read.ptx.sreg.envreg1"() : () -> i32
    %63 = "nvvm.read.ptx.sreg.envreg2"() : () -> i32
    %64 = "nvvm.read.ptx.sreg.envreg3"() : () -> i32
    %65 = "nvvm.read.ptx.sreg.envreg4"() : () -> i32
    %66 = "nvvm.read.ptx.sreg.envreg5"() : () -> i32
    %67 = "nvvm.read.ptx.sreg.envreg6"() : () -> i32
    %68 = "nvvm.read.ptx.sreg.envreg7"() : () -> i32
    %69 = "nvvm.read.ptx.sreg.envreg8"() : () -> i32
    %70 = "nvvm.read.ptx.sreg.envreg9"() : () -> i32
    %71 = "nvvm.read.ptx.sreg.envreg10"() : () -> i32
    %72 = "nvvm.read.ptx.sreg.envreg11"() : () -> i32
    %73 = "nvvm.read.ptx.sreg.envreg12"() : () -> i32
    %74 = "nvvm.read.ptx.sreg.envreg13"() : () -> i32
    %75 = "nvvm.read.ptx.sreg.envreg14"() : () -> i32
    %76 = "nvvm.read.ptx.sreg.envreg15"() : () -> i32
    %77 = "nvvm.read.ptx.sreg.envreg16"() : () -> i32
    %78 = "nvvm.read.ptx.sreg.envreg17"() : () -> i32
    %79 = "nvvm.read.ptx.sreg.envreg18"() : () -> i32
    %80 = "nvvm.read.ptx.sreg.envreg19"() : () -> i32
    %81 = "nvvm.read.ptx.sreg.envreg20"() : () -> i32
    %82 = "nvvm.read.ptx.sreg.envreg21"() : () -> i32
    %83 = "nvvm.read.ptx.sreg.envreg22"() : () -> i32
    %84 = "nvvm.read.ptx.sreg.envreg23"() : () -> i32
    %85 = "nvvm.read.ptx.sreg.envreg24"() : () -> i32
    %86 = "nvvm.read.ptx.sreg.envreg25"() : () -> i32
    %87 = "nvvm.read.ptx.sreg.envreg26"() : () -> i32
    %88 = "nvvm.read.ptx.sreg.envreg27"() : () -> i32
    %89 = "nvvm.read.ptx.sreg.envreg28"() : () -> i32
    %90 = "nvvm.read.ptx.sreg.envreg29"() : () -> i32
    %91 = "nvvm.read.ptx.sreg.envreg30"() : () -> i32
    %92 = "nvvm.read.ptx.sreg.envreg31"() : () -> i32
    %93 = "nvvm.read.ptx.sreg.lanemask.eq"() : () -> i32
    %94 = "nvvm.read.ptx.sreg.lanemask.le"() : () -> i32
    %95 = "nvvm.read.ptx.sreg.lanemask.lt"() : () -> i32
    %96 = "nvvm.read.ptx.sreg.lanemask.ge"() : () -> i32
    %97 = "nvvm.read.ptx.sreg.lanemask.gt"() : () -> i32
    %98 = "nvvm.read.ptx.sreg.tid.x"() <{range = #llvm.constant_range<i32, 0, 0>}> : () -> i32
    %99 = "nvvm.read.ptx.sreg.tid.x"() <{range = #llvm.constant_range<i32, -1, -1>}> : () -> i32
    %100 = "nvvm.read.ptx.sreg.total.smem.size"() : () -> i32
    %101 = "nvvm.read.ptx.sreg.dynamic.smem.size"() : () -> i32
    %102 = "nvvm.read.ptx.sreg.aggr.smem.size"() : () -> i32
    "llvm.return"(%23) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1, ptr<6>)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_sp_scale_d_imm_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg51: !llvm.ptr<6>, %arg52: i64, %arg53: i64, %arg54: i64, %arg55: i32, %arg56: i1, %arg57: !llvm.ptr<6>):
    %22 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "nvvm.tcgen05.mma.sp"(%arg51, %arg52, %arg54, %arg55, %arg56, %arg57, %22) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, !llvm.ptr<6>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_wmma_store_d_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg47: !llvm.ptr, %arg48: i32, %arg49: f64, %arg50: f64):
    "nvvm.wmma.store"(%arg47, %arg49, %arg50, %arg48) <{eltype = #nvvm.mma_type<f64>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32}> : (!llvm.ptr, f64, f64, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i16, i16, i32, i16, i16)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mxf4_blockscale_mma", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg31: i32, %arg32: i32, %arg33: i32, %arg34: i32, %arg35: i32, %arg36: i32, %arg37: f32, %arg38: f32, %arg39: f32, %arg40: f32, %arg41: i32, %arg42: i16, %arg43: i16, %arg44: i32, %arg45: i16, %arg46: i16):
    %21 = "nvvm.mma.block_scale"(%arg31, %arg32, %arg33, %arg34, %arg35, %arg36, %arg37, %arg38, %arg39, %arg40, %arg41, %arg42, %arg43, %arg44, %arg45, %arg46) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 4, 2, 4, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%21) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32, i16, i16, i32, i16, i16)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mxf4_sp_blockscale_mma", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg12: i32, %arg13: i32, %arg14: i32, %arg15: i32, %arg16: i32, %arg17: i32, %arg18: i32, %arg19: i32, %arg20: f32, %arg21: f32, %arg22: f32, %arg23: f32, %arg24: i32, %arg25: i32, %arg26: i16, %arg27: i16, %arg28: i32, %arg29: i16, %arg30: i16):
    %19 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %20 = "nvvm.mma.sp.block_scale"(%arg12, %arg13, %arg14, %arg15, %arg16, %arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23, %arg24, %19, %arg25, %arg26, %arg27, %arg28, %arg29, %arg30) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1>, orderedMetadata, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 128>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%20) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "st_matrix", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: !llvm.ptr<3>, %arg8: i32, %arg9: i32, %arg10: i32, %arg11: i32):
    "nvvm.stmatrix"(%arg7, %arg8) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8) <{eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8, %arg9) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>, i32, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8, %arg9) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>, i32, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8, %arg9) <{eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>}> : (!llvm.ptr<3>, i32, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8, %arg9, %arg10, %arg11) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8, %arg9, %arg10, %arg11) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "nvvm.stmatrix"(%arg7, %arg8, %arg9, %arg10, %arg11) <{eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>}> : (!llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i64, i64, i64, i32, i1)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_tcgen05_mma_scale_d_imm_cta_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr<6>, %arg2: i64, %arg3: i64, %arg4: i64, %arg5: i32, %arg6: i1):
    %18 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<discard>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<lastuse>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<fill>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<f16>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "nvvm.tcgen05.mma"(%arg1, %arg2, %arg4, %arg5, %arg6, %18) <{collectorOp = #nvvm.tcgen05_mma_collectorop<use>, ctaGroup = #nvvm.cta_group<cta_1>, kind = #nvvm.tcgen05_mma_kind<tf32>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (!llvm.ptr<6>, i64, i64, i32, i1, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "ld_matrix", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>) -> i32
    %1 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %2 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<row>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %3 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>) -> i32
    %4 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %5 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b16>, layout = #nvvm.mma_layout<col>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %6 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<row>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>}> : (!llvm.ptr<3>) -> i32
    %7 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<row>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %8 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<row>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %9 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<row>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>}> : (!llvm.ptr<3>) -> i32
    %10 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<row>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %11 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<row>, num = 4 : i32, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %12 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %13 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %14 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %15 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    %16 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<col>, num = 1 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
    %17 = "nvvm.ldmatrix"(%arg0) <{eltType = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>, layout = #nvvm.mma_layout<col>, num = 2 : i32, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>}> : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
