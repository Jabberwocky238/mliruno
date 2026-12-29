//! gpu 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attr, AttrData, Context, RegionId, StaticSingleAssignment, Sym, Ty, ValueId};

#[allow(unused_imports)]
use crate::ir::{Args, EntryArg};
#[allow(unused_imports)]
use crate::{Body, Cursor, DynamicSizes, IRParse, IRPrint, mlir, ParseError, Printer};

mod attrs;
mod types;
pub use attrs::{AddressSpace, AllReduceOperation, BarrierScope, BroadcastType, CompilationTarget, Dimension, GPUBlockMapping, GPULaneMapping, GPUMappingMask, GPUMemorySpaceMapping, GPUThreadMapping, GPUWarpMapping, GPUWarpgroupMapping, MappingId, MMAElementwiseOp, Object, ParallelLoopDimMapping, Processor, Prune2To4SpMatFlag, SelectObject, ShuffleMode, SpGEMMWorkEstimationOrComputeKind, TransposeMode};
pub use types::{AsyncToken, MmaMatrix, NamedBarrier, SparseDnTensorHandle, SparseSpGEMMOpHandle, SparseSpMatHandle};
use crate::traits::{AnyIntegerOrFloat, GPUObjectArrayAttr, GPU_AsyncToken, GPU_DynamicSharedMemRef, GPU_MMAMatrix, GPU_MMAMemRef, GPU_MMAStoreSrc, GPU_NamedBarrier, GPU_PrintfArg, GPU_SparseDnTensorHandle, GPU_SparseSpGEMMOpHandle, GPU_SparseSpMatHandle, GpuAllocSymbols, MemcpyCompatible, MmaLoad, MmaStore, NamedBarrierScope};
use crate::verifys::{DynamicSharedMemory, GpuReturn};
#[mlir::dialect(
    "gpu",
    types(
        AsyncToken,
        MmaMatrix,
        NamedBarrier,
        SparseDnTensorHandle,
        SparseSpGEMMOpHandle,
        SparseSpMatHandle
    ),
    attrs(
        AddressSpace,
        AllReduceOperation,
        BarrierScope,
        BroadcastType,
        Dimension,
        GPUBlockMapping,
        GPULaneMapping,
        GPUMappingMask,
        GPUMemorySpaceMapping,
        GPUThreadMapping,
        GPUWarpMapping,
        GPUWarpgroupMapping,
        MMAElementwiseOp,
        Object,
        ParallelLoopDimMapping,
        Prune2To4SpMatFlag,
        SelectObject,
        ShuffleMode,
        SpGEMMWorkEstimationOrComputeKind,
        TransposeMode
    )
)]
pub struct GpuDialect;

impl GpuDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Gpu)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AllReduceOp>();
        d.register_op::<BallotOp>();
        d.register_op::<BarrierOp>();
        d.register_op::<BinaryOp>();
        d.register_op::<BlockDimOp>();
        d.register_op::<BlockIdOp>();
        d.register_op::<ClusterBlockIdOp>();
        d.register_op::<ClusterDimOp>();
        d.register_op::<ClusterDimBlocksOp>();
        d.register_op::<ClusterIdOp>();
        d.register_op::<Create2To4SpMatOp>();
        d.register_op::<CreateBsrOp>();
        d.register_op::<CreateCooOp>();
        d.register_op::<CreateCooAoSOp>();
        d.register_op::<CreateCscOp>();
        d.register_op::<CreateCsrOp>();
        d.register_op::<CreateDnTensorOp>();
        d.register_op::<DeallocOp>();
        d.register_op::<DestroyDnTensorOp>();
        d.register_op::<DestroySpMatOp>();
        d.register_op::<DynamicSharedMemoryOp>();
        d.register_op::<Func>();
        d.register_op::<GlobalIdOp>();
        d.register_op::<GridDimOp>();
        d.register_op::<HostRegisterOp>();
        d.register_op::<HostUnregisterOp>();
        d.register_op::<InitializeNamedBarrierOp>();
        d.register_op::<LaneIdOp>();
        d.register_op::<LaunchOp>();
        d.register_op::<LaunchFunc>();
        d.register_op::<MemcpyOp>();
        d.register_op::<MemsetOp>();
        d.register_op::<GPUModuleOp>();
        d.register_op::<NumSubgroupsOp>();
        d.register_op::<AllocOp>();
        d.register_op::<PrintfOp>();
        d.register_op::<ReturnOp>();
        d.register_op::<RotateOp>();
        d.register_op::<SDDMMOp>();
        d.register_op::<SDDMMBufferSizeOp>();
        d.register_op::<SetCsrPointersOp>();
        d.register_op::<SetDefaultDeviceOp>();
        d.register_op::<ShuffleOp>();
        d.register_op::<SpGEMMCopyOp>();
        d.register_op::<SpGEMMCreateDescrOp>();
        d.register_op::<SpGEMMDestroyDescrOp>();
        d.register_op::<SpGEMMWorkEstimationOrComputeOp>();
        d.register_op::<SpMatGetSizeOp>();
        d.register_op::<SpMMOp>();
        d.register_op::<SpMMBufferSizeOp>();
        d.register_op::<SpMVOp>();
        d.register_op::<SpMVBufferSizeOp>();
        d.register_op::<SubgroupBroadcastOp>();
        d.register_op::<SubgroupIdOp>();
        d.register_op::<SubgroupMmaComputeOp>();
        d.register_op::<SubgroupMmaConstantMatrixOp>();
        d.register_op::<SubgroupMmaElementwiseOp>();
        d.register_op::<SubgroupMmaExtractThreadLocalOp>();
        d.register_op::<SubgroupMmaInsertThreadLocalOp>();
        d.register_op::<SubgroupMmaLoadMatrixOp>();
        d.register_op::<SubgroupMmaStoreMatrixOp>();
        d.register_op::<SubgroupReduceOp>();
        d.register_op::<SubgroupSizeOp>();
        d.register_op::<TerminatorOp>();
        d.register_op::<ThreadIdOp>();
        d.register_op::<WaitOp>();
        d.register_op::<WarpExecuteOnLane0Op>();
        d.register_op::<YieldOp>();
        d
    }
}

/// MLIR 的 `GPU_IndexOp::getAsmResultNames`：op 名去掉 `gpu.`，加 `_` 与维度（`%thread_id_x`）
fn index_names(name: &str, dimension: Dimension) -> Vec<Option<String>> {
    vec![Some(format!("{}_{}", name.strip_prefix("gpu.").unwrap_or(name), crate::Cases::word(dimension)))]
}

mod all_reduce;
mod ballot;
mod barrier;
mod binary;
mod block_dim;
mod block_id;
mod cluster_block_id;
mod cluster_dim;
mod cluster_dim_blocks;
mod cluster_id;
mod create_2to4_spmat;
mod create_bsr;
mod create_coo;
mod create_coo_aos;
mod create_csc;
mod create_csr;
mod create_dn_tensor;
mod dealloc;
mod destroy_dn_tensor;
mod destroy_sp_mat;
mod dynamic_shared_memory;
mod func;
mod global_id;
mod grid_dim;
mod host_register;
mod host_unregister;
mod initialize_named_barrier;
mod lane_id;
mod launch;
mod launch_func;
mod memcpy;
mod memset;
mod module;
mod num_subgroups;
mod op_alloc;
mod printf;
mod return_;
mod rotate;
mod sddmm;
mod sddmm_buffer_size;
mod set_csr_pointers;
mod set_default_device;
mod shuffle;
mod spgemm_copy;
mod spgemm_create_descr;
mod spgemm_destroy_descr;
mod spgemm_work_estimation_or_compute;
mod spmat_get_size;
mod spmm;
mod spmm_buffer_size;
mod spmv;
mod spmv_buffer_size;
mod subgroup_broadcast;
mod subgroup_id;
mod subgroup_mma_compute;
mod subgroup_mma_constant_matrix;
mod subgroup_mma_elementwise;
mod subgroup_mma_extract_thread_local;
mod subgroup_mma_insert_thread_local;
mod subgroup_mma_load_matrix;
mod subgroup_mma_store_matrix;
mod subgroup_reduce;
mod subgroup_size;
mod terminator;
mod thread_id;
mod wait;
mod warp_execute_on_lane_0;
mod yield_;

pub use all_reduce::AllReduceOp;
pub use ballot::BallotOp;
pub use barrier::BarrierOp;
pub use binary::BinaryOp;
pub use block_dim::BlockDimOp;
pub use block_id::BlockIdOp;
pub use cluster_block_id::ClusterBlockIdOp;
pub use cluster_dim::ClusterDimOp;
pub use cluster_dim_blocks::ClusterDimBlocksOp;
pub use cluster_id::ClusterIdOp;
pub use create_2to4_spmat::Create2To4SpMatOp;
pub use create_bsr::CreateBsrOp;
pub use create_coo::CreateCooOp;
pub use create_coo_aos::CreateCooAoSOp;
pub use create_csc::CreateCscOp;
pub use create_csr::CreateCsrOp;
pub use create_dn_tensor::CreateDnTensorOp;
pub use dealloc::DeallocOp;
pub use destroy_dn_tensor::DestroyDnTensorOp;
pub use destroy_sp_mat::DestroySpMatOp;
pub use dynamic_shared_memory::DynamicSharedMemoryOp;
pub use func::Func;
pub use global_id::GlobalIdOp;
pub use grid_dim::GridDimOp;
pub use host_register::HostRegisterOp;
pub use host_unregister::HostUnregisterOp;
pub use initialize_named_barrier::InitializeNamedBarrierOp;
pub use lane_id::LaneIdOp;
pub use launch::LaunchOp;
pub use launch_func::LaunchFunc;
pub use memcpy::MemcpyOp;
pub use memset::MemsetOp;
pub use module::GPUModuleOp;
pub use num_subgroups::NumSubgroupsOp;
pub use op_alloc::AllocOp;
pub use printf::PrintfOp;
pub use return_::ReturnOp;
pub use rotate::RotateOp;
pub use sddmm::SDDMMOp;
pub use sddmm_buffer_size::SDDMMBufferSizeOp;
pub use set_csr_pointers::SetCsrPointersOp;
pub use set_default_device::SetDefaultDeviceOp;
pub use shuffle::ShuffleOp;
pub use spgemm_copy::SpGEMMCopyOp;
pub use spgemm_create_descr::SpGEMMCreateDescrOp;
pub use spgemm_destroy_descr::SpGEMMDestroyDescrOp;
pub use spgemm_work_estimation_or_compute::SpGEMMWorkEstimationOrComputeOp;
pub use spmat_get_size::SpMatGetSizeOp;
pub use spmm::SpMMOp;
pub use spmm_buffer_size::SpMMBufferSizeOp;
pub use spmv::SpMVOp;
pub use spmv_buffer_size::SpMVBufferSizeOp;
pub use subgroup_broadcast::SubgroupBroadcastOp;
pub use subgroup_id::SubgroupIdOp;
pub use subgroup_mma_compute::SubgroupMmaComputeOp;
pub use subgroup_mma_constant_matrix::SubgroupMmaConstantMatrixOp;
pub use subgroup_mma_elementwise::SubgroupMmaElementwiseOp;
pub use subgroup_mma_extract_thread_local::SubgroupMmaExtractThreadLocalOp;
pub use subgroup_mma_insert_thread_local::SubgroupMmaInsertThreadLocalOp;
pub use subgroup_mma_load_matrix::SubgroupMmaLoadMatrixOp;
pub use subgroup_mma_store_matrix::SubgroupMmaStoreMatrixOp;
pub use subgroup_reduce::SubgroupReduceOp;
pub use subgroup_size::SubgroupSizeOp;
pub use terminator::TerminatorOp;
pub use thread_id::ThreadIdOp;
pub use wait::WaitOp;
pub use warp_execute_on_lane_0::WarpExecuteOnLane0Op;
pub use yield_::YieldOp;

#[cfg(test)]
mod test_params;
