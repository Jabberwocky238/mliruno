//! nvvm 方言（按上游 NVVMOps.td 由 scripts/port/td_dialect.py 生成，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attr, BlockId, Context, RegionId, StaticSingleAssignment, Sym, Ty, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
pub use attrs::{BarrierReduction, BlockScaleFormat, CTAGroupKind, CacheEvictionPriority, ClusterLaunchControlQueryType, DotAccumulateType, FPRoundingMode, GridDepActionKind, LdStMatrixEltType, LdStMatrixShape, LoadCacheModifierKind, MMAB1Op, MMABlockScaleKind, MMAFrag, MMAIntOverflow, MMAKind, MMALayout, MMAShape, MMATypes, MatchSyncKind, MemOrderKind, MemScopeKind, NVVMMemorySpace, NVVMTarget, PermuteMode, PrefetchCacheLevel, ProxyKind, ReductionKind, SaturationMode, ScaleVecSize, SetMaxRegisterAction, SharedSpace, ShflKind, TMALoadMode, TMAReduxKind, TMAStoreMode, Tcgen05CpMulticast, Tcgen05CpShape, Tcgen05CpSrcFormat, Tcgen05FenceKind, Tcgen05LdStShape, Tcgen05MMABlockScale, Tcgen05MMACollectorBBuffer, Tcgen05MMACollectorOp, Tcgen05MMAKind, Tcgen05WaitKind, TensormapElemtype, TensormapField, TensormapFillMode, TensormapInterleaveLayout, TensormapSwizzleAtomicity, TensormapSwizzleMode, VoteSyncKind, WGMMAScaleIn, WGMMAScaleOut, WGMMATypes};

#[mlir::dialect(
    "nvvm",
    attrs(
        BarrierReduction,
        BlockScaleFormat,
        CTAGroupKind,
        CacheEvictionPriority,
        ClusterLaunchControlQueryType,
        DotAccumulateType,
        FPRoundingMode,
        GridDepActionKind,
        LdStMatrixEltType,
        LdStMatrixShape,
        LoadCacheModifierKind,
        MMAB1Op,
        MMABlockScaleKind,
        MMAFrag,
        MMAIntOverflow,
        MMAKind,
        MMALayout,
        MMAShape,
        MMATypes,
        MatchSyncKind,
        MemOrderKind,
        MemScopeKind,
        NVVMMemorySpace,
        NVVMTarget,
        PermuteMode,
        PrefetchCacheLevel,
        ProxyKind,
        ReductionKind,
        SaturationMode,
        ScaleVecSize,
        SetMaxRegisterAction,
        SharedSpace,
        ShflKind,
        TMALoadMode,
        TMAReduxKind,
        TMAStoreMode,
        Tcgen05CpMulticast,
        Tcgen05CpShape,
        Tcgen05CpSrcFormat,
        Tcgen05FenceKind,
        Tcgen05LdStShape,
        Tcgen05MMABlockScale,
        Tcgen05MMACollectorBBuffer,
        Tcgen05MMACollectorOp,
        Tcgen05MMAKind,
        Tcgen05WaitKind,
        TensormapElemtype,
        TensormapField,
        TensormapFillMode,
        TensormapInterleaveLayout,
        TensormapSwizzleAtomicity,
        TensormapSwizzleMode,
        VoteSyncKind,
        WGMMAScaleIn,
        WGMMAScaleOut,
        WGMMATypes,
    )
)]
pub struct NvvmDialect;

impl NvvmDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Nvvm)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AddFOp>();
        d.register_op::<AggrSmemSizeOp>();
        d.register_op::<BarrierArriveOp>();
        d.register_op::<BarrierOp>();
        d.register_op::<BarrierReductionOp>();
        d.register_op::<BlockDimXOp>();
        d.register_op::<BlockDimYOp>();
        d.register_op::<BlockDimZOp>();
        d.register_op::<BlockIdXOp>();
        d.register_op::<BlockIdYOp>();
        d.register_op::<BlockIdZOp>();
        d.register_op::<BlockInClusterIdXOp>();
        d.register_op::<BlockInClusterIdYOp>();
        d.register_op::<BlockInClusterIdZOp>();
        d.register_op::<BreakpointOp>();
        d.register_op::<BulkStoreOp>();
        d.register_op::<Clock64Op>();
        d.register_op::<ClockOp>();
        d.register_op::<ClusterArriveOp>();
        d.register_op::<ClusterArriveRelaxedOp>();
        d.register_op::<ClusterDimOp>();
        d.register_op::<ClusterDimBlocksXOp>();
        d.register_op::<ClusterDimBlocksYOp>();
        d.register_op::<ClusterDimBlocksZOp>();
        d.register_op::<ClusterDimXOp>();
        d.register_op::<ClusterDimYOp>();
        d.register_op::<ClusterDimZOp>();
        d.register_op::<ClusterIdOp>();
        d.register_op::<ClusterIdXOp>();
        d.register_op::<ClusterIdYOp>();
        d.register_op::<ClusterIdZOp>();
        d.register_op::<ClusterLaunchControlQueryCancelOp>();
        d.register_op::<ClusterLaunchControlTryCancelOp>();
        d.register_op::<ClusterWaitOp>();
        d.register_op::<ConvertBF16x2ToF4x2Op>();
        d.register_op::<ConvertBF16x2ToF6x2Op>();
        d.register_op::<ConvertBF16x2ToF8x2Op>();
        d.register_op::<ConvertBF16x2ToS2F6x2Op>();
        d.register_op::<ConvertF16x2ToF4x2Op>();
        d.register_op::<ConvertF16x2ToF6x2Op>();
        d.register_op::<ConvertF16x2ToF8x2Op>();
        d.register_op::<ConvertF32x2ToBF16x2Op>();
        d.register_op::<ConvertF32x2ToF16x2Op>();
        d.register_op::<ConvertF32x2ToF4x2Op>();
        d.register_op::<ConvertF32x2ToF6x2Op>();
        d.register_op::<ConvertF32x2ToF8x2Op>();
        d.register_op::<ConvertF32x2ToS2F6x2Op>();
        d.register_op::<ConvertF32x4ToF4x4Op>();
        d.register_op::<ConvertF32x4ToF6x4Op>();
        d.register_op::<ConvertF32x4ToF8x4Op>();
        d.register_op::<ConvertF4x2ToBF16x2Op>();
        d.register_op::<ConvertF4x2ToF16x2Op>();
        d.register_op::<ConvertF6x2ToBF16x2Op>();
        d.register_op::<ConvertF6x2ToF16x2Op>();
        d.register_op::<ConvertF8x2ToBF16x2Op>();
        d.register_op::<ConvertF8x2ToF16x2Op>();
        d.register_op::<ConvertFloatToTF32Op>();
        d.register_op::<ConvertS2F6x2ToBF16x2Op>();
        d.register_op::<CosOp>();
        d.register_op::<CpAsyncBulkCommitGroupOp>();
        d.register_op::<CpAsyncBulkGlobalToSharedClusterOp>();
        d.register_op::<CpAsyncBulkPrefetchOp>();
        d.register_op::<CpAsyncBulkSharedCTAToGlobalOp>();
        d.register_op::<CpAsyncBulkSharedCTAToSharedClusterOp>();
        d.register_op::<CpAsyncBulkTensorGlobalToSharedClusterOp>();
        d.register_op::<CpAsyncBulkTensorPrefetchOp>();
        d.register_op::<CpAsyncBulkTensorReduceOp>();
        d.register_op::<CpAsyncBulkTensorSharedCTAToGlobalOp>();
        d.register_op::<CpAsyncBulkWaitGroupOp>();
        d.register_op::<CpAsyncCommitGroupOp>();
        d.register_op::<CpAsyncMBarrierArriveOp>();
        d.register_op::<CpAsyncOp>();
        d.register_op::<CpAsyncWaitGroupOp>();
        d.register_op::<DivFOp>();
        d.register_op::<DotAccumulate2WayOp>();
        d.register_op::<DotAccumulate4WayOp>();
        d.register_op::<DynamicSmemSizeOp>();
        d.register_op::<ElectSyncOp>();
        d.register_op::<EnvReg0Op>();
        d.register_op::<EnvReg10Op>();
        d.register_op::<EnvReg11Op>();
        d.register_op::<EnvReg12Op>();
        d.register_op::<EnvReg13Op>();
        d.register_op::<EnvReg14Op>();
        d.register_op::<EnvReg15Op>();
        d.register_op::<EnvReg16Op>();
        d.register_op::<EnvReg17Op>();
        d.register_op::<EnvReg18Op>();
        d.register_op::<EnvReg19Op>();
        d.register_op::<EnvReg1Op>();
        d.register_op::<EnvReg20Op>();
        d.register_op::<EnvReg21Op>();
        d.register_op::<EnvReg22Op>();
        d.register_op::<EnvReg23Op>();
        d.register_op::<EnvReg24Op>();
        d.register_op::<EnvReg25Op>();
        d.register_op::<EnvReg26Op>();
        d.register_op::<EnvReg27Op>();
        d.register_op::<EnvReg28Op>();
        d.register_op::<EnvReg29Op>();
        d.register_op::<EnvReg2Op>();
        d.register_op::<EnvReg30Op>();
        d.register_op::<EnvReg31Op>();
        d.register_op::<EnvReg3Op>();
        d.register_op::<EnvReg4Op>();
        d.register_op::<EnvReg5Op>();
        d.register_op::<EnvReg6Op>();
        d.register_op::<EnvReg7Op>();
        d.register_op::<EnvReg8Op>();
        d.register_op::<EnvReg9Op>();
        d.register_op::<Ex2Op>();
        d.register_op::<ExitOp>();
        d.register_op::<FenceMbarrierInitOp>();
        d.register_op::<FenceProxyAcquireOp>();
        d.register_op::<FenceProxyOp>();
        d.register_op::<FenceProxyReleaseOp>();
        d.register_op::<FenceProxySyncRestrictOp>();
        d.register_op::<FenceScClusterOp>();
        d.register_op::<FenceSyncRestrictOp>();
        d.register_op::<FmaOp>();
        d.register_op::<GlobalTimerLoOp>();
        d.register_op::<GlobalTimerOp>();
        d.register_op::<GridDimXOp>();
        d.register_op::<GridDimYOp>();
        d.register_op::<GridDimZOp>();
        d.register_op::<GridIdOp>();
        d.register_op::<GriddepcontrolOp>();
        d.register_op::<InlinePtxOp>();
        d.register_op::<LaneIdOp>();
        d.register_op::<LaneMaskEqOp>();
        d.register_op::<LaneMaskGeOp>();
        d.register_op::<LaneMaskGtOp>();
        d.register_op::<LaneMaskLeOp>();
        d.register_op::<LaneMaskLtOp>();
        d.register_op::<LdMatrixOp>();
        d.register_op::<Log2Op>();
        d.register_op::<MBarrierArriveDropExpectTxOp>();
        d.register_op::<MBarrierArriveDropNocompleteOp>();
        d.register_op::<MBarrierArriveDropOp>();
        d.register_op::<MBarrierArriveExpectTxOp>();
        d.register_op::<MBarrierArriveNocompleteOp>();
        d.register_op::<MBarrierArriveOp>();
        d.register_op::<MBarrierCompleteTxOp>();
        d.register_op::<MBarrierExpectTxOp>();
        d.register_op::<MBarrierInitOp>();
        d.register_op::<MBarrierInvalOp>();
        d.register_op::<MBarrierTestWaitOp>();
        d.register_op::<MBarrierTryWaitOp>();
        d.register_op::<MBarrierTryWaitParityOp>();
        d.register_op::<MapaOp>();
        d.register_op::<MatchSyncOp>();
        d.register_op::<MembarOp>();
        d.register_op::<MmaBlockScaleOp>();
        d.register_op::<MmaOp>();
        d.register_op::<MmaSpBlockScaleOp>();
        d.register_op::<MmaSpOp>();
        d.register_op::<MovMatrixOp>();
        d.register_op::<NanosleepOp>();
        d.register_op::<PMEventOp>();
        d.register_op::<PermuteOp>();
        d.register_op::<PrefetchOp>();
        d.register_op::<RcpApproxFtzF32Op>();
        d.register_op::<ReduxOp>();
        d.register_op::<RsqrtOp>();
        d.register_op::<SetMaxRegisterOp>();
        d.register_op::<ShflOp>();
        d.register_op::<SinOp>();
        d.register_op::<SmDimOp>();
        d.register_op::<SmIdOp>();
        d.register_op::<SqrtApproxOp>();
        d.register_op::<SqrtOp>();
        d.register_op::<StMatrixOp>();
        d.register_op::<SubFOp>();
        d.register_op::<SyncWarpOp>();
        d.register_op::<Tcgen05AllocOp>();
        d.register_op::<Tcgen05CommitOp>();
        d.register_op::<Tcgen05CpOp>();
        d.register_op::<Tcgen05DeallocOp>();
        d.register_op::<Tcgen05FenceOp>();
        d.register_op::<Tcgen05LdOp>();
        d.register_op::<Tcgen05LdRedOp>();
        d.register_op::<Tcgen05MMABlockScaleOp>();
        d.register_op::<Tcgen05MMAOp>();
        d.register_op::<Tcgen05MMASparseBlockScaleOp>();
        d.register_op::<Tcgen05MMASparseOp>();
        d.register_op::<Tcgen05MMAWsOp>();
        d.register_op::<Tcgen05MMAWsSparseOp>();
        d.register_op::<Tcgen05MmaSmemDescOp>();
        d.register_op::<Tcgen05RelinquishAllocPermitOp>();
        d.register_op::<Tcgen05ShiftOp>();
        d.register_op::<Tcgen05StOp>();
        d.register_op::<Tcgen05WaitOp>();
        d.register_op::<TensormapReplaceOp>();
        d.register_op::<ThreadIdXOp>();
        d.register_op::<ThreadIdYOp>();
        d.register_op::<ThreadIdZOp>();
        d.register_op::<TotalSmemSizeOp>();
        d.register_op::<VoteSyncOp>();
        d.register_op::<WMMALoadOp>();
        d.register_op::<WMMAMmaOp>();
        d.register_op::<WMMAStoreOp>();
        d.register_op::<WarpDimOp>();
        d.register_op::<WarpIdOp>();
        d.register_op::<WarpSizeOp>();
        d.register_op::<WgmmaFenceAlignedOp>();
        d.register_op::<WgmmaGroupSyncAlignedOp>();
        d.register_op::<WgmmaMmaAsyncOp>();
        d.register_op::<WgmmaWaitGroupSyncOp>();
        d
    }
}

mod mma_tables;
pub(crate) use mma_tables::{WMMA_LOAD, WMMA_MMA, WMMA_STORE};
mod addf;
mod read_ptx_sreg_aggr_smem_size;
mod barrier_arrive;
mod barrier;
mod barrier_reduction;
mod read_ptx_sreg_ntid_x;
mod read_ptx_sreg_ntid_y;
mod read_ptx_sreg_ntid_z;
mod read_ptx_sreg_ctaid_x;
mod read_ptx_sreg_ctaid_y;
mod read_ptx_sreg_ctaid_z;
mod read_ptx_sreg_cluster_ctaid_x;
mod read_ptx_sreg_cluster_ctaid_y;
mod read_ptx_sreg_cluster_ctaid_z;
mod breakpoint;
mod st_bulk;
mod read_ptx_sreg_clock64;
mod read_ptx_sreg_clock;
mod cluster_arrive;
mod cluster_arrive_relaxed;
mod read_ptx_sreg_cluster_nctarank;
mod read_ptx_sreg_cluster_nctaid_x;
mod read_ptx_sreg_cluster_nctaid_y;
mod read_ptx_sreg_cluster_nctaid_z;
mod read_ptx_sreg_nclusterid_x;
mod read_ptx_sreg_nclusterid_y;
mod read_ptx_sreg_nclusterid_z;
mod read_ptx_sreg_cluster_ctarank;
mod read_ptx_sreg_clusterid_x;
mod read_ptx_sreg_clusterid_y;
mod read_ptx_sreg_clusterid_z;
mod clusterlaunchcontrol_query_cancel;
mod clusterlaunchcontrol_try_cancel;
mod cluster_wait;
mod convert_bf16x2_to_f4x2;
mod convert_bf16x2_to_f6x2;
mod convert_bf16x2_to_f8x2;
mod convert_bf16x2_to_s2f6x2;
mod convert_f16x2_to_f4x2;
mod convert_f16x2_to_f6x2;
mod convert_f16x2_to_f8x2;
mod convert_f32x2_to_bf16x2;
mod convert_f32x2_to_f16x2;
mod convert_f32x2_to_f4x2;
mod convert_f32x2_to_f6x2;
mod convert_f32x2_to_f8x2;
mod convert_f32x2_to_s2f6x2;
mod convert_f32x4_to_f4x4;
mod convert_f32x4_to_f6x4;
mod convert_f32x4_to_f8x4;
mod convert_f4x2_to_bf16x2;
mod convert_f4x2_to_f16x2;
mod convert_f6x2_to_bf16x2;
mod convert_f6x2_to_f16x2;
mod convert_f8x2_to_bf16x2;
mod convert_f8x2_to_f16x2;
mod convert_float_to_tf32;
mod convert_s2f6x2_to_bf16x2;
mod cos;
mod cp_async_bulk_commit_group;
mod cp_async_bulk_shared_cluster_global;
mod cp_async_bulk_prefetch;
mod cp_async_bulk_global_shared_cta;
mod cp_async_bulk_shared_cluster_shared_cta;
mod cp_async_bulk_tensor_shared_cluster_global;
mod cp_async_bulk_tensor_prefetch;
mod cp_async_bulk_tensor_reduce;
mod cp_async_bulk_tensor_global_shared_cta;
mod cp_async_bulk_wait_group;
mod cp_async_commit_group;
mod cp_async_mbarrier_arrive;
mod cp_async_shared_global;
mod cp_async_wait_group;
mod divf;
mod dot_accumulate_2way;
mod dot_accumulate_4way;
mod read_ptx_sreg_dynamic_smem_size;
mod elect_sync;
mod read_ptx_sreg_envreg0;
mod read_ptx_sreg_envreg10;
mod read_ptx_sreg_envreg11;
mod read_ptx_sreg_envreg12;
mod read_ptx_sreg_envreg13;
mod read_ptx_sreg_envreg14;
mod read_ptx_sreg_envreg15;
mod read_ptx_sreg_envreg16;
mod read_ptx_sreg_envreg17;
mod read_ptx_sreg_envreg18;
mod read_ptx_sreg_envreg19;
mod read_ptx_sreg_envreg1;
mod read_ptx_sreg_envreg20;
mod read_ptx_sreg_envreg21;
mod read_ptx_sreg_envreg22;
mod read_ptx_sreg_envreg23;
mod read_ptx_sreg_envreg24;
mod read_ptx_sreg_envreg25;
mod read_ptx_sreg_envreg26;
mod read_ptx_sreg_envreg27;
mod read_ptx_sreg_envreg28;
mod read_ptx_sreg_envreg29;
mod read_ptx_sreg_envreg2;
mod read_ptx_sreg_envreg30;
mod read_ptx_sreg_envreg31;
mod read_ptx_sreg_envreg3;
mod read_ptx_sreg_envreg4;
mod read_ptx_sreg_envreg5;
mod read_ptx_sreg_envreg6;
mod read_ptx_sreg_envreg7;
mod read_ptx_sreg_envreg8;
mod read_ptx_sreg_envreg9;
mod ex2;
mod exit;
mod fence_mbarrier_init;
mod fence_proxy_acquire;
mod fence_proxy;
mod fence_proxy_release;
mod fence_proxy_sync_restrict;
mod fence_sc_cluster;
mod fence_sync_restrict;
mod fma;
mod read_ptx_sreg_globaltimer_lo;
mod read_ptx_sreg_globaltimer;
mod read_ptx_sreg_nctaid_x;
mod read_ptx_sreg_nctaid_y;
mod read_ptx_sreg_nctaid_z;
mod read_ptx_sreg_gridid;
mod griddepcontrol;
mod inline_ptx;
mod read_ptx_sreg_laneid;
mod read_ptx_sreg_lanemask_eq;
mod read_ptx_sreg_lanemask_ge;
mod read_ptx_sreg_lanemask_gt;
mod read_ptx_sreg_lanemask_le;
mod read_ptx_sreg_lanemask_lt;
mod ldmatrix;
mod log2;
mod mbarrier_arrive_drop_expect_tx;
mod mbarrier_arrive_drop_nocomplete;
mod mbarrier_arrive_drop;
mod mbarrier_arrive_expect_tx;
mod mbarrier_arrive_nocomplete;
mod mbarrier_arrive;
mod mbarrier_complete_tx;
mod mbarrier_expect_tx;
mod mbarrier_init;
mod mbarrier_inval;
mod mbarrier_test_wait;
mod mbarrier_try_wait;
mod mbarrier_try_wait_parity;
mod mapa;
mod match_sync;
mod memory_barrier;
mod mma_block_scale;
mod mma_sync;
mod mma_sp_block_scale;
mod mma_sp_sync;
mod movmatrix;
mod nanosleep;
mod pmevent;
mod prmt;
mod prefetch;
mod rcp_approx_ftz_f;
mod redux_sync;
mod rsqrt;
mod setmaxregister;
mod shfl_sync;
mod sin;
mod read_ptx_sreg_nsmid;
mod read_ptx_sreg_smid;
mod sqrt_approx;
mod sqrt;
mod stmatrix;
mod subf;
mod bar_warp_sync;
mod tcgen05_alloc;
mod tcgen05_commit;
mod tcgen05_cp;
mod tcgen05_dealloc;
mod tcgen05_fence;
mod tcgen05_ld;
mod tcgen05_ld_red;
mod tcgen05_mma_block_scale;
mod tcgen05_mma;
mod tcgen05_mma_sp_block_scale;
mod tcgen05_mma_sp;
mod tcgen05_mma_ws;
mod tcgen05_mma_ws_sp;
mod tcgen05_mma_smem_desc;
mod tcgen05_relinquish_alloc_permit;
mod tcgen05_shift;
mod tcgen05_st;
mod tcgen05_wait;
mod tensormap_replace;
mod read_ptx_sreg_tid_x;
mod read_ptx_sreg_tid_y;
mod read_ptx_sreg_tid_z;
mod read_ptx_sreg_total_smem_size;
mod vote_sync;
mod wmma_load;
mod wmma_mma;
mod wmma_store;
mod read_ptx_sreg_nwarpid;
mod read_ptx_sreg_warpid;
mod read_ptx_sreg_warpsize;
mod wgmma_fence_aligned;
mod wgmma_commit_group_sync_aligned;
mod wgmma_mma_async;
mod wgmma_wait_group_sync_aligned;

pub use addf::AddFOp;
pub use read_ptx_sreg_aggr_smem_size::AggrSmemSizeOp;
pub use barrier_arrive::BarrierArriveOp;
pub use barrier::BarrierOp;
pub use barrier_reduction::BarrierReductionOp;
pub use read_ptx_sreg_ntid_x::BlockDimXOp;
pub use read_ptx_sreg_ntid_y::BlockDimYOp;
pub use read_ptx_sreg_ntid_z::BlockDimZOp;
pub use read_ptx_sreg_ctaid_x::BlockIdXOp;
pub use read_ptx_sreg_ctaid_y::BlockIdYOp;
pub use read_ptx_sreg_ctaid_z::BlockIdZOp;
pub use read_ptx_sreg_cluster_ctaid_x::BlockInClusterIdXOp;
pub use read_ptx_sreg_cluster_ctaid_y::BlockInClusterIdYOp;
pub use read_ptx_sreg_cluster_ctaid_z::BlockInClusterIdZOp;
pub use breakpoint::BreakpointOp;
pub use st_bulk::BulkStoreOp;
pub use read_ptx_sreg_clock64::Clock64Op;
pub use read_ptx_sreg_clock::ClockOp;
pub use cluster_arrive::ClusterArriveOp;
pub use cluster_arrive_relaxed::ClusterArriveRelaxedOp;
pub use read_ptx_sreg_cluster_nctarank::ClusterDimOp;
pub use read_ptx_sreg_cluster_nctaid_x::ClusterDimBlocksXOp;
pub use read_ptx_sreg_cluster_nctaid_y::ClusterDimBlocksYOp;
pub use read_ptx_sreg_cluster_nctaid_z::ClusterDimBlocksZOp;
pub use read_ptx_sreg_nclusterid_x::ClusterDimXOp;
pub use read_ptx_sreg_nclusterid_y::ClusterDimYOp;
pub use read_ptx_sreg_nclusterid_z::ClusterDimZOp;
pub use read_ptx_sreg_cluster_ctarank::ClusterIdOp;
pub use read_ptx_sreg_clusterid_x::ClusterIdXOp;
pub use read_ptx_sreg_clusterid_y::ClusterIdYOp;
pub use read_ptx_sreg_clusterid_z::ClusterIdZOp;
pub use clusterlaunchcontrol_query_cancel::ClusterLaunchControlQueryCancelOp;
pub use clusterlaunchcontrol_try_cancel::ClusterLaunchControlTryCancelOp;
pub use cluster_wait::ClusterWaitOp;
pub use convert_bf16x2_to_f4x2::ConvertBF16x2ToF4x2Op;
pub use convert_bf16x2_to_f6x2::ConvertBF16x2ToF6x2Op;
pub use convert_bf16x2_to_f8x2::ConvertBF16x2ToF8x2Op;
pub use convert_bf16x2_to_s2f6x2::ConvertBF16x2ToS2F6x2Op;
pub use convert_f16x2_to_f4x2::ConvertF16x2ToF4x2Op;
pub use convert_f16x2_to_f6x2::ConvertF16x2ToF6x2Op;
pub use convert_f16x2_to_f8x2::ConvertF16x2ToF8x2Op;
pub use convert_f32x2_to_bf16x2::ConvertF32x2ToBF16x2Op;
pub use convert_f32x2_to_f16x2::ConvertF32x2ToF16x2Op;
pub use convert_f32x2_to_f4x2::ConvertF32x2ToF4x2Op;
pub use convert_f32x2_to_f6x2::ConvertF32x2ToF6x2Op;
pub use convert_f32x2_to_f8x2::ConvertF32x2ToF8x2Op;
pub use convert_f32x2_to_s2f6x2::ConvertF32x2ToS2F6x2Op;
pub use convert_f32x4_to_f4x4::ConvertF32x4ToF4x4Op;
pub use convert_f32x4_to_f6x4::ConvertF32x4ToF6x4Op;
pub use convert_f32x4_to_f8x4::ConvertF32x4ToF8x4Op;
pub use convert_f4x2_to_bf16x2::ConvertF4x2ToBF16x2Op;
pub use convert_f4x2_to_f16x2::ConvertF4x2ToF16x2Op;
pub use convert_f6x2_to_bf16x2::ConvertF6x2ToBF16x2Op;
pub use convert_f6x2_to_f16x2::ConvertF6x2ToF16x2Op;
pub use convert_f8x2_to_bf16x2::ConvertF8x2ToBF16x2Op;
pub use convert_f8x2_to_f16x2::ConvertF8x2ToF16x2Op;
pub use convert_float_to_tf32::ConvertFloatToTF32Op;
pub use convert_s2f6x2_to_bf16x2::ConvertS2F6x2ToBF16x2Op;
pub use cos::CosOp;
pub use cp_async_bulk_commit_group::CpAsyncBulkCommitGroupOp;
pub use cp_async_bulk_shared_cluster_global::CpAsyncBulkGlobalToSharedClusterOp;
pub use cp_async_bulk_prefetch::CpAsyncBulkPrefetchOp;
pub use cp_async_bulk_global_shared_cta::CpAsyncBulkSharedCTAToGlobalOp;
pub use cp_async_bulk_shared_cluster_shared_cta::CpAsyncBulkSharedCTAToSharedClusterOp;
pub use cp_async_bulk_tensor_shared_cluster_global::CpAsyncBulkTensorGlobalToSharedClusterOp;
pub use cp_async_bulk_tensor_prefetch::CpAsyncBulkTensorPrefetchOp;
pub use cp_async_bulk_tensor_reduce::CpAsyncBulkTensorReduceOp;
pub use cp_async_bulk_tensor_global_shared_cta::CpAsyncBulkTensorSharedCTAToGlobalOp;
pub use cp_async_bulk_wait_group::CpAsyncBulkWaitGroupOp;
pub use cp_async_commit_group::CpAsyncCommitGroupOp;
pub use cp_async_mbarrier_arrive::CpAsyncMBarrierArriveOp;
pub use cp_async_shared_global::CpAsyncOp;
pub use cp_async_wait_group::CpAsyncWaitGroupOp;
pub use divf::DivFOp;
pub use dot_accumulate_2way::DotAccumulate2WayOp;
pub use dot_accumulate_4way::DotAccumulate4WayOp;
pub use read_ptx_sreg_dynamic_smem_size::DynamicSmemSizeOp;
pub use elect_sync::ElectSyncOp;
pub use read_ptx_sreg_envreg0::EnvReg0Op;
pub use read_ptx_sreg_envreg10::EnvReg10Op;
pub use read_ptx_sreg_envreg11::EnvReg11Op;
pub use read_ptx_sreg_envreg12::EnvReg12Op;
pub use read_ptx_sreg_envreg13::EnvReg13Op;
pub use read_ptx_sreg_envreg14::EnvReg14Op;
pub use read_ptx_sreg_envreg15::EnvReg15Op;
pub use read_ptx_sreg_envreg16::EnvReg16Op;
pub use read_ptx_sreg_envreg17::EnvReg17Op;
pub use read_ptx_sreg_envreg18::EnvReg18Op;
pub use read_ptx_sreg_envreg19::EnvReg19Op;
pub use read_ptx_sreg_envreg1::EnvReg1Op;
pub use read_ptx_sreg_envreg20::EnvReg20Op;
pub use read_ptx_sreg_envreg21::EnvReg21Op;
pub use read_ptx_sreg_envreg22::EnvReg22Op;
pub use read_ptx_sreg_envreg23::EnvReg23Op;
pub use read_ptx_sreg_envreg24::EnvReg24Op;
pub use read_ptx_sreg_envreg25::EnvReg25Op;
pub use read_ptx_sreg_envreg26::EnvReg26Op;
pub use read_ptx_sreg_envreg27::EnvReg27Op;
pub use read_ptx_sreg_envreg28::EnvReg28Op;
pub use read_ptx_sreg_envreg29::EnvReg29Op;
pub use read_ptx_sreg_envreg2::EnvReg2Op;
pub use read_ptx_sreg_envreg30::EnvReg30Op;
pub use read_ptx_sreg_envreg31::EnvReg31Op;
pub use read_ptx_sreg_envreg3::EnvReg3Op;
pub use read_ptx_sreg_envreg4::EnvReg4Op;
pub use read_ptx_sreg_envreg5::EnvReg5Op;
pub use read_ptx_sreg_envreg6::EnvReg6Op;
pub use read_ptx_sreg_envreg7::EnvReg7Op;
pub use read_ptx_sreg_envreg8::EnvReg8Op;
pub use read_ptx_sreg_envreg9::EnvReg9Op;
pub use ex2::Ex2Op;
pub use exit::ExitOp;
pub use fence_mbarrier_init::FenceMbarrierInitOp;
pub use fence_proxy_acquire::FenceProxyAcquireOp;
pub use fence_proxy::FenceProxyOp;
pub use fence_proxy_release::FenceProxyReleaseOp;
pub use fence_proxy_sync_restrict::FenceProxySyncRestrictOp;
pub use fence_sc_cluster::FenceScClusterOp;
pub use fence_sync_restrict::FenceSyncRestrictOp;
pub use fma::FmaOp;
pub use read_ptx_sreg_globaltimer_lo::GlobalTimerLoOp;
pub use read_ptx_sreg_globaltimer::GlobalTimerOp;
pub use read_ptx_sreg_nctaid_x::GridDimXOp;
pub use read_ptx_sreg_nctaid_y::GridDimYOp;
pub use read_ptx_sreg_nctaid_z::GridDimZOp;
pub use read_ptx_sreg_gridid::GridIdOp;
pub use griddepcontrol::GriddepcontrolOp;
pub use inline_ptx::InlinePtxOp;
pub use read_ptx_sreg_laneid::LaneIdOp;
pub use read_ptx_sreg_lanemask_eq::LaneMaskEqOp;
pub use read_ptx_sreg_lanemask_ge::LaneMaskGeOp;
pub use read_ptx_sreg_lanemask_gt::LaneMaskGtOp;
pub use read_ptx_sreg_lanemask_le::LaneMaskLeOp;
pub use read_ptx_sreg_lanemask_lt::LaneMaskLtOp;
pub use ldmatrix::LdMatrixOp;
pub use log2::Log2Op;
pub use mbarrier_arrive_drop_expect_tx::MBarrierArriveDropExpectTxOp;
pub use mbarrier_arrive_drop_nocomplete::MBarrierArriveDropNocompleteOp;
pub use mbarrier_arrive_drop::MBarrierArriveDropOp;
pub use mbarrier_arrive_expect_tx::MBarrierArriveExpectTxOp;
pub use mbarrier_arrive_nocomplete::MBarrierArriveNocompleteOp;
pub use mbarrier_arrive::MBarrierArriveOp;
pub use mbarrier_complete_tx::MBarrierCompleteTxOp;
pub use mbarrier_expect_tx::MBarrierExpectTxOp;
pub use mbarrier_init::MBarrierInitOp;
pub use mbarrier_inval::MBarrierInvalOp;
pub use mbarrier_test_wait::MBarrierTestWaitOp;
pub use mbarrier_try_wait::MBarrierTryWaitOp;
pub use mbarrier_try_wait_parity::MBarrierTryWaitParityOp;
pub use mapa::MapaOp;
pub use match_sync::MatchSyncOp;
pub use memory_barrier::MembarOp;
pub use mma_block_scale::MmaBlockScaleOp;
pub use mma_sync::MmaOp;
pub use mma_sp_block_scale::MmaSpBlockScaleOp;
pub use mma_sp_sync::MmaSpOp;
pub use movmatrix::MovMatrixOp;
pub use nanosleep::NanosleepOp;
pub use pmevent::PMEventOp;
pub use prmt::PermuteOp;
pub use prefetch::PrefetchOp;
pub use rcp_approx_ftz_f::RcpApproxFtzF32Op;
pub use redux_sync::ReduxOp;
pub use rsqrt::RsqrtOp;
pub use setmaxregister::SetMaxRegisterOp;
pub use shfl_sync::ShflOp;
pub use sin::SinOp;
pub use read_ptx_sreg_nsmid::SmDimOp;
pub use read_ptx_sreg_smid::SmIdOp;
pub use sqrt_approx::SqrtApproxOp;
pub use sqrt::SqrtOp;
pub use stmatrix::StMatrixOp;
pub use subf::SubFOp;
pub use bar_warp_sync::SyncWarpOp;
pub use tcgen05_alloc::Tcgen05AllocOp;
pub use tcgen05_commit::Tcgen05CommitOp;
pub use tcgen05_cp::Tcgen05CpOp;
pub use tcgen05_dealloc::Tcgen05DeallocOp;
pub use tcgen05_fence::Tcgen05FenceOp;
pub use tcgen05_ld::Tcgen05LdOp;
pub use tcgen05_ld_red::Tcgen05LdRedOp;
pub use tcgen05_mma_block_scale::Tcgen05MMABlockScaleOp;
pub use tcgen05_mma::Tcgen05MMAOp;
pub use tcgen05_mma_sp_block_scale::Tcgen05MMASparseBlockScaleOp;
pub use tcgen05_mma_sp::Tcgen05MMASparseOp;
pub use tcgen05_mma_ws::Tcgen05MMAWsOp;
pub use tcgen05_mma_ws_sp::Tcgen05MMAWsSparseOp;
pub use tcgen05_mma_smem_desc::Tcgen05MmaSmemDescOp;
pub use tcgen05_relinquish_alloc_permit::Tcgen05RelinquishAllocPermitOp;
pub use tcgen05_shift::Tcgen05ShiftOp;
pub use tcgen05_st::Tcgen05StOp;
pub use tcgen05_wait::Tcgen05WaitOp;
pub use tensormap_replace::TensormapReplaceOp;
pub use read_ptx_sreg_tid_x::ThreadIdXOp;
pub use read_ptx_sreg_tid_y::ThreadIdYOp;
pub use read_ptx_sreg_tid_z::ThreadIdZOp;
pub use read_ptx_sreg_total_smem_size::TotalSmemSizeOp;
pub use vote_sync::VoteSyncOp;
pub use wmma_load::WMMALoadOp;
pub use wmma_mma::WMMAMmaOp;
pub use wmma_store::WMMAStoreOp;
pub use read_ptx_sreg_nwarpid::WarpDimOp;
pub use read_ptx_sreg_warpid::WarpIdOp;
pub use read_ptx_sreg_warpsize::WarpSizeOp;
pub use wgmma_fence_aligned::WgmmaFenceAlignedOp;
pub use wgmma_commit_group_sync_aligned::WgmmaGroupSyncAlignedOp;
pub use wgmma_mma_async::WgmmaMmaAsyncOp;
pub use wgmma_wait_group_sync_aligned::WgmmaWaitGroupSyncOp;

use crate::traits::{AddSubF, BulkLoad, BulkStore, ConvertBf16x2ToF8x2, ConvertF16x2ToF8x2, ConvertF32x2ToBf16x2, ConvertF32x2ToF16x2, ConvertF32x2ToF4x2, ConvertF32x2ToF6x2, ConvertF32x2ToF8x2, ConvertF32x4ToF4x4, ConvertF32x4ToF6x4, ConvertF32x4ToF8x4, ConvertF8x2ToBf16x2, ConvertToTf32, CpAsync, DivF, FenceProxy, FenceProxySyncRestrict, FenceProxyUni, Fma, LLVMStructType, MBarrierArrive, MBarrierArriveExpectTx, MBarrierScope, Mapa, MatchSync, MmaBlockScale, MmaSpBlockScale, MmaSpSync, MovMatrix, NvvmLdMatrix, NvvmMmaSync, NvvmPrefetch, Permute, PmEvent, QueryCancel, Redux, SetMaxRegister, Shfl, Sqrt, StMatrix, Tcgen05Cp, Tcgen05Ld, Tcgen05LdRed, Tcgen05LdRedVector, Tcgen05LdStVector, Tcgen05Mma, Tcgen05MmaBlockScale, Tcgen05St, TensorLoad, TensorPrefetch, TensorReduce, TensorStore, TensormapReplace, VoteSync, WgmmaMmaAsync, WmmaLoad, WmmaMma, WmmaStore};
#[cfg(test)]
mod test_verify;
