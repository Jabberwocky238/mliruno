//! The `gpu` dialect, as upstream's `GPUOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::FunctionType;
use crate::NamedAttr;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Str;
use crate::Type;
use crate::RegionId;
use crate::ValueId;
use crate::print::Printer;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;

mod _syntax;
pub use _syntax::*;
mod all_reduce;
pub use all_reduce::*;
mod ballot;
pub use ballot::*;
mod barrier;
pub use barrier::*;
mod binary;
pub use binary::*;
mod block_dim;
pub use block_dim::*;
mod block_id;
pub use block_id::*;
mod cluster_block_id;
pub use cluster_block_id::*;
mod cluster_dim;
pub use cluster_dim::*;
mod cluster_dim_blocks;
pub use cluster_dim_blocks::*;
mod cluster_id;
pub use cluster_id::*;
mod create_2to4_spmat;
pub use create_2to4_spmat::*;
mod create_bsr;
pub use create_bsr::*;
mod create_coo;
pub use create_coo::*;
mod create_coo_aos;
pub use create_coo_aos::*;
mod create_csc;
pub use create_csc::*;
mod create_csr;
pub use create_csr::*;
mod create_dn_tensor;
pub use create_dn_tensor::*;
mod dealloc;
pub use dealloc::*;
mod destroy_dn_tensor;
pub use destroy_dn_tensor::*;
mod destroy_sp_mat;
pub use destroy_sp_mat::*;
mod dynamic_shared_memory;
pub use dynamic_shared_memory::*;
mod func;
pub use func::*;
mod global_id;
pub use global_id::*;
mod grid_dim;
pub use grid_dim::*;
mod host_register;
pub use host_register::*;
mod host_unregister;
pub use host_unregister::*;
mod initialize_named_barrier;
pub use initialize_named_barrier::*;
mod lane_id;
pub use lane_id::*;
mod launch;
pub use launch::*;
mod launch_func;
pub use launch_func::*;
mod memcpy;
pub use memcpy::*;
mod memset;
pub use memset::*;
mod module;
pub use module::*;
mod num_subgroups;
pub use num_subgroups::*;
mod op_alloc;
pub use op_alloc::*;
mod printf;
pub use printf::*;
mod r#return;
pub use r#return::*;
mod rotate;
pub use rotate::*;
mod sddmm;
pub use sddmm::*;
mod sddmm_buffer_size;
pub use sddmm_buffer_size::*;
mod set_csr_pointers;
pub use set_csr_pointers::*;
mod set_default_device;
pub use set_default_device::*;
mod shuffle;
pub use shuffle::*;
mod spgemm_copy;
pub use spgemm_copy::*;
mod spgemm_create_descr;
pub use spgemm_create_descr::*;
mod spgemm_destroy_descr;
pub use spgemm_destroy_descr::*;
mod spgemm_work_estimation_or_compute;
pub use spgemm_work_estimation_or_compute::*;
mod spmat_get_size;
pub use spmat_get_size::*;
mod spmm;
pub use spmm::*;
mod spmm_buffer_size;
pub use spmm_buffer_size::*;
mod spmv;
pub use spmv::*;
mod spmv_buffer_size;
pub use spmv_buffer_size::*;
mod subgroup_broadcast;
pub use subgroup_broadcast::*;
mod subgroup_id;
pub use subgroup_id::*;
mod subgroup_mma_compute;
pub use subgroup_mma_compute::*;
mod subgroup_mma_constant_matrix;
pub use subgroup_mma_constant_matrix::*;
mod subgroup_mma_elementwise;
pub use subgroup_mma_elementwise::*;
mod subgroup_mma_extract_thread_local;
pub use subgroup_mma_extract_thread_local::*;
mod subgroup_mma_insert_thread_local;
pub use subgroup_mma_insert_thread_local::*;
mod subgroup_mma_load_matrix;
pub use subgroup_mma_load_matrix::*;
mod subgroup_mma_store_matrix;
pub use subgroup_mma_store_matrix::*;
mod subgroup_reduce;
pub use subgroup_reduce::*;
mod subgroup_size;
pub use subgroup_size::*;
mod terminator;
pub use terminator::*;
mod thread_id;
pub use thread_id::*;
mod wait;
pub use wait::*;
mod warp_execute_on_lane_0;
pub use warp_execute_on_lane_0::*;
mod _verify;
mod r#yield;
pub use r#yield::*;

/// The `gpu` dialect.
#[mlir::dialect(
    "gpu",
    ops = [
        AllReduceOp<'a>,
        AllocOp<'a>,
        BallotOp<'a>,
        BarrierOp<'a>,
        BinaryOp<'a>,
        BlockDimOp<'a>,
        BlockIdOp<'a>,
        ClusterBlockIdOp<'a>,
        ClusterDimBlocksOp<'a>,
        ClusterDimOp<'a>,
        ClusterIdOp<'a>,
        Create2To4SpMatOp<'a>,
        CreateBsrOp<'a>,
        CreateCooAoSOp<'a>,
        CreateCooOp<'a>,
        CreateCscOp<'a>,
        CreateCsrOp<'a>,
        CreateDnTensorOp<'a>,
        DeallocOp<'a>,
        DestroyDnTensorOp<'a>,
        DestroySpMatOp<'a>,
        DynamicSharedMemoryOp<'a>,
        crate::dialects::gpu::Func<'a>,
        GPUModuleOp<'a>,
        GlobalIdOp<'a>,
        GridDimOp<'a>,
        HostRegisterOp<'a>,
        HostUnregisterOp<'a>,
        InitializeNamedBarrierOp<'a>,
        LaneIdOp<'a>,
        crate::dialects::gpu::LaunchFunc<'a>,
        crate::dialects::gpu::LaunchOp<'a>,
        MemcpyOp<'a>,
        MemsetOp<'a>,
        NumSubgroupsOp<'a>,
        PrintfOp<'a>,
        ReturnOp<'a>,
        RotateOp<'a>,
        SDDMMBufferSizeOp<'a>,
        SDDMMOp<'a>,
        SetCsrPointersOp<'a>,
        SetDefaultDeviceOp<'a>,
        ShuffleOp<'a>,
        SpGEMMCopyOp<'a>,
        SpGEMMCreateDescrOp<'a>,
        SpGEMMDestroyDescrOp<'a>,
        SpGEMMWorkEstimationOrComputeOp<'a>,
        SpMMBufferSizeOp<'a>,
        SpMMOp<'a>,
        SpMVBufferSizeOp<'a>,
        SpMVOp<'a>,
        SpMatGetSizeOp<'a>,
        SubgroupBroadcastOp<'a>,
        SubgroupIdOp<'a>,
        SubgroupMmaComputeOp<'a>,
        SubgroupMmaConstantMatrixOp<'a>,
        SubgroupMmaElementwiseOp<'a>,
        SubgroupMmaExtractThreadLocalOp<'a>,
        SubgroupMmaInsertThreadLocalOp<'a>,
        SubgroupMmaLoadMatrixOp<'a>,
        SubgroupMmaStoreMatrixOp<'a>,
        SubgroupReduceOp<'a>,
        SubgroupSizeOp<'a>,
        TerminatorOp<'a>,
        ThreadIdOp<'a>,
        WaitOp<'a>,
        crate::dialects::gpu::WarpExecuteOnLane0Op<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        ConditionallySpeculatable(
            SubgroupBroadcastOp
        ),
        SymbolOpInterface(
            BinaryOp,
            Func,
            GPUModuleOp
        ),
        CallableOpInterface(
            Func
        ),
        FunctionOpInterface(
            Func
        )
    ]
)]
pub enum GpuDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept gpu_combined_0 {
            input: r#"module attributes {gpu.container_module} {

  func.func @matmul(%arg0: index) {
    %token0 = gpu.wait async
    %mem1, %token1 = gpu.alloc async [%token0] (%arg0) : memref<?xf16>
    %mem2, %token2 = gpu.alloc async [%token1] (%arg0) : memref<?xf16>
    %spmat, %token4 = gpu.create_2to4_spmat async [%token2] {PRUNE_AND_CHECK} %arg0, %arg0, %mem1:  memref<?xf16>
    %dnmat, %token5 = gpu.create_dn_tensor async [%token4]  %mem2, %arg0, %arg0 : index, index into memref<?xf16>
    %bufferSz0, %bufferSz1, %bufferSz2, %token6 = gpu.spmm_buffer_size async [%token5] %spmat, %dnmat, %dnmat : index,index,index into f16
    %token7 = gpu.spmm async [%token6] %spmat, %dnmat, %dnmat, %mem2, %mem2, %mem2 : memref<?xf16>,memref<?xf16>,memref<?xf16> into f16
    %token8 = gpu.destroy_sp_mat async [%token7] %spmat
    %token9 = gpu.destroy_dn_tensor async [%token8] %dnmat
    gpu.wait [%token9]
    return
  }

}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @matmul(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xf16>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf16>
    %spMat, %asyncToken_2 = gpu.create_2to4_spmat async [%asyncToken_1]{PRUNE_AND_CHECK} %arg0, %arg0, %memref : memref<?xf16>
    %dnTensor, %asyncToken_3 = gpu.create_dn_tensor async [%asyncToken_2] %memref_0, %arg0, %arg0 : index, index into memref<?xf16>
    %bufferSzs:3, %asyncToken_4 = gpu.spmm_buffer_size async [%asyncToken_3] %spMat, %dnTensor, %dnTensor : index, index, index into f16
    %1 = gpu.spmm async [%asyncToken_4] %spMat, %dnTensor, %dnTensor, %memref_0, %memref_0, %memref_0 : memref<?xf16>, memref<?xf16>, memref<?xf16> into f16
    %2 = gpu.destroy_sp_mat async [%1] %spMat
    %3 = gpu.destroy_dn_tensor async [%2] %dnTensor
    gpu.wait [%3]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf16>, !gpu.async.token)
    %3:2 = "gpu.create_2to4_spmat"(%2#1, %arg0, %arg0, %1#0) <{pruneFlag = #gpu<prune_2to4_spmat_flag PRUNE_AND_CHECK>}> : (!gpu.async.token, index, index, memref<?xf16>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %4:2 = "gpu.create_dn_tensor"(%3#1, %2#0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf16>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %5:4 = "gpu.spmm_buffer_size"(%4#1, %3#0, %4#0, %4#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, resultSegmentSizes = array<i32: 3, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, index, index, !gpu.async.token)
    %6 = "gpu.spmm"(%5#3, %3#0, %4#0, %4#0, %2#0, %2#0, %2#0) <{computeType = f16, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 3>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf16>, memref<?xf16>, memref<?xf16>) -> !gpu.async.token
    %7 = "gpu.destroy_sp_mat"(%6, %3#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %8 = "gpu.destroy_dn_tensor"(%7, %4#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept gpu_combined_1 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Int8, Kernel], []>, #spirv.resource_limits<>>
} {
  func.func @main() {
    %c1   = arith.constant 1 : index
    %c100 = arith.constant 100: i32
    %cst_f32 = arith.constant 314.4: f32

    gpu.launch_func @kernels1::@printf_args
        blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)
        args(%c100: i32, %cst_f32: f32)
    return
  }

   gpu.module @kernels1 {
    gpu.func @printf_args(%arg0: i32, %arg1: f32) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<>} {
        %0 = gpu.block_id x
        %1 = gpu.block_id y
        %2 = gpu.thread_id x

        gpu.printf "\nHello, world : %d %f \n Thread id: %d\n", %arg0, %arg1, %2: i32, f32, index

        gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Int8, Kernel], []>, #spirv.resource_limits<>>} {
  func.func @main() {
    %c1 = arith.constant 1 : index
    %c100_i32 = arith.constant 100 : i32
    %cst = arith.constant 3.144000e+02 : f32
    gpu.launch_func  @kernels1::@printf_args blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  args(%c100_i32 : i32, %cst : f32)
    return
  }
  gpu.module @kernels1 {
    gpu.func @printf_args(%arg0: i32, %arg1: f32) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<>} {
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %thread_id_x = gpu.thread_id x
      gpu.printf "\0AHello, world : %d %f \0A Thread id: %d\0A", %arg0, %arg1, %thread_id_x : i32, f32, index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 3.144000e+02 : f32}> : () -> f32
    "gpu.launch_func"(%3, %3, %3, %3, %3, %3, %4, %5) <{kernel = @kernels1::@printf_args, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 2, 0>}> : (index, index, index, index, index, index, i32, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels1"}> ({
    "gpu.func"() <{function_type = (i32, f32) -> (), kernel}> ({
    ^bb0(%arg0: i32, %arg1: f32):
      %0 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.printf"(%arg0, %arg1, %2) <{format = "\0AHello, world : %d %f \0A Thread id: %d\0A"}> : (i32, f32, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<>, sym_name = "printf_args"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Int8, Kernel], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept gpu_combined_2 {
            input: r#"gpu.module @test_module {
  func.func @gpu_index_ops()
      -> (index, index, index, index, index, index,
          index, index, index, index, index, index,
          index, index, index) {

    %tIdX = gpu.thread_id x
    %tIdY = gpu.thread_id y
    %tIdZ = gpu.thread_id z

    %bDimX = gpu.block_dim x
    %bDimY = gpu.block_dim y
    %bDimZ = gpu.block_dim z

    %bIdX = gpu.block_id x
    %bIdY = gpu.block_id y
    %bIdZ = gpu.block_id z

    %gDimX = gpu.grid_dim x
    %gDimY = gpu.grid_dim y
    %gDimZ = gpu.grid_dim z

    %laneId = gpu.lane_id

    %subgroupSize = gpu.subgroup_size : index

    %subgroupSize2 = gpu.subgroup_size upper_bound 64 : index

    func.return %tIdX, %tIdY, %tIdZ, %bDimX, %bDimY, %bDimZ,
               %bIdX, %bIdY, %bIdZ, %gDimX, %gDimY, %gDimZ,
               %laneId, %subgroupSize, %subgroupSize2
        : index, index, index, index, index, index,
          index, index, index, index, index, index,
          index, index, index
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_index_ops() -> (index, index, index, index, index, index, index, index, index, index, index, index, index, index, index) {
      %thread_id_x = gpu.thread_id x
      %thread_id_y = gpu.thread_id y
      %thread_id_z = gpu.thread_id z
      %block_dim_x = gpu.block_dim x
      %block_dim_y = gpu.block_dim y
      %block_dim_z = gpu.block_dim z
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %block_id_z = gpu.block_id z
      %grid_dim_x = gpu.grid_dim x
      %grid_dim_y = gpu.grid_dim y
      %grid_dim_z = gpu.grid_dim z
      %0 = gpu.lane_id
      %1 = gpu.subgroup_size : index
      %2 = gpu.subgroup_size upper_bound 64 : index
      return %thread_id_x, %thread_id_y, %thread_id_z, %block_dim_x, %block_dim_y, %block_dim_z, %block_id_x, %block_id_y, %block_id_z, %grid_dim_x, %grid_dim_y, %grid_dim_z, %0, %1, %2 : index, index, index, index, index, index, index, index, index, index, index, index, index, index, index
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = () -> (index, index, index, index, index, index, index, index, index, index, index, index, index, index, index), sym_name = "gpu_index_ops"}> ({
      %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.thread_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.block_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.block_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.block_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %7 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %8 = "gpu.block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %9 = "gpu.grid_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %10 = "gpu.grid_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %11 = "gpu.grid_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %12 = "gpu.lane_id"() : () -> index
      %13 = "gpu.subgroup_size"() : () -> index
      %14 = "gpu.subgroup_size"() <{upper_bound = 64 : index}> : () -> index
      "func.return"(%0, %1, %2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12, %13, %14) : (index, index, index, index, index, index, index, index, index, index, index, index, index, index, index) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_0 {
            input: r#"module attributes {gpu.container_module} {

  func.func @matvec(%arg0: index) {
    %token0 = gpu.wait async
    %mem1, %token1 = gpu.alloc async [%token0] (%arg0) : memref<?xindex>
    %mem2, %token2 = gpu.alloc async [%token1] (%arg0) : memref<?xf64>
    %spmat, %token4 = gpu.create_coo async [%token2] %arg0, %arg0, %arg0, %mem1, %mem1, %mem2 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %dnvec, %token5 = gpu.create_dn_tensor async [%token4] %mem2, %arg0 : index into memref<?xf64>
    %bufferSz, %token6 = gpu.spmv_buffer_size async [%token5] %spmat, %dnvec, %dnvec into f64
    %token7 = gpu.spmv async [%token6] %spmat, %dnvec, %dnvec, %mem2 : memref<?xf64> into f64
    %token8 = gpu.destroy_sp_mat async [%token7] %spmat
    %token9 = gpu.destroy_dn_tensor async [%token8] %dnvec
    gpu.wait [%token9]
    return
  }

  func.func @matmul(%arg0: index) {
    %token0 = gpu.wait async
    %mem1, %token1 = gpu.alloc async [%token0] (%arg0) : memref<?xindex>
    %mem2, %token2 = gpu.alloc async [%token1] (%arg0) : memref<?xf64>
    %spmat, %token4 = gpu.create_csr async [%token2] %arg0, %arg0, %arg0, %mem1, %mem1, %mem2 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %dnmat, %token5 = gpu.create_dn_tensor async [%token4] %mem2, %arg0, %arg0 : index, index into memref<?xf64>
    %bufferSz, %token6 = gpu.spmm_buffer_size async [%token5] %spmat, %dnmat, %dnmat : index into f64
    %token7 = gpu.spmm async [%token6] %spmat, %dnmat, %dnmat, %mem2 : memref<?xf64> into f64
    %token8 = gpu.destroy_sp_mat async [%token7] %spmat
    %token9 = gpu.destroy_dn_tensor async [%token8] %dnmat
    gpu.wait [%token9]
    return
  }

  func.func @spgemm(%arg0: index) {
    %token0 = gpu.wait async
    %mem1, %token1 = gpu.alloc async [%token0] (%arg0) : memref<?xindex>
    %mem2, %token2 = gpu.alloc async [%token1] (%arg0) : memref<?xf32>
    %spmatA, %token3 = gpu.create_csr async [%token2] %arg0, %arg0, %arg0, %mem1, %mem1, %mem2 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %spmatB, %token4 = gpu.create_csr async [%token3] %arg0, %arg0, %arg0, %mem1, %mem1, %mem2 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %spmatC, %token5 = gpu.create_csr async [%token4] %arg0, %arg0, %arg0, %mem1, %mem1, %mem2 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %spgemmDesc, %token6 = gpu.spgemm_create_descr async [%token5]
    %alloc = memref.alloc() : memref<0xi8>  // nullptr
    %c0 = arith.constant 0 : index
    %bufferSz1, %token7 = gpu.spgemm_work_estimation_or_compute async
                            [%token6]{WORK_ESTIMATION}
                            %spmatA, %spmatB, %spmatC,
			    %spgemmDesc, %c0, %alloc: f32 into memref<0xi8>
    %bufferSz2, %token8 = gpu.spgemm_work_estimation_or_compute async
                               [%token7]{COMPUTE}
			       %spmatA, %spmatB, %spmatC,
                               %spgemmDesc, %c0, %alloc: f32 into memref<0xi8>
    %rows, %cols, %nnz, %token9 = gpu.spmat_get_size async [%token8] %spmatC
    %token10 = gpu.set_csr_pointers async [%token8] %spmatC, %mem1, %mem1, %mem2 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %token11 = gpu.spgemm_copy async [%token10] %spmatA, %spmatB, %spmatC, %spgemmDesc: f32
    %token12 = gpu.spgemm_destroy_descr async [%token11] %spgemmDesc
    %token13 = gpu.destroy_sp_mat async [%token12] %spmatA
    %token14 = gpu.destroy_sp_mat async [%token13] %spmatB
    %token15 = gpu.destroy_sp_mat async [%token14] %spmatC
    gpu.wait [%token15]
    return
  }

  func.func @sddmm(%arg0: index) {
    %token0 = gpu.wait async
    %mem1, %token1 = gpu.alloc async [%token0] (%arg0) : memref<?xindex>
    %mem2, %token2 = gpu.alloc async [%token1] (%arg0) : memref<?xf64>
    %spmat, %token4 = gpu.create_csr async [%token2] %arg0, %arg0, %arg0, %mem1, %mem1, %mem2 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %dnmat, %token5 = gpu.create_dn_tensor async [%token4] %mem2, %arg0, %arg0 : index, index into memref<?xf64>
    %bufferSz, %token6 = gpu.sddmm_buffer_size async [%token5] %dnmat, %dnmat, %spmat into f64
    %token7 = gpu.sddmm async [%token6] %dnmat, %dnmat, %spmat, %mem2 : memref<?xf64> into f64
    %token8 = gpu.destroy_sp_mat async [%token7] %spmat
    %token9 = gpu.destroy_dn_tensor async [%token8] %dnmat
    gpu.wait [%token9]
    return
  }

  func.func @csc_and_bsr(%arg0: index) {
    %token0 = gpu.wait async
    %mem1, %token1 = gpu.alloc async [%token0] (%arg0) : memref<?xindex>
    %mem2, %token2 = gpu.alloc async [%token1] (%arg0) : memref<?xf64>
    %csc, %token3 = gpu.create_csc async [%token2]
      %arg0, %arg0, %arg0, %mem1, %mem1, %mem2
      : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %bsr, %token4 = gpu.create_bsr async [%token3]
      %arg0, %arg0, %arg0, %arg0, %arg0, %mem1, %mem1, %mem2
      : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %token5 = gpu.destroy_sp_mat async [%token4] %csc
    %token6 = gpu.destroy_sp_mat async [%token5] %bsr
    gpu.wait [%token6]
    return
  }

}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @matvec(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xindex>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf64>
    %spmat, %asyncToken_2 = gpu.create_coo async [%asyncToken_1] %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %dnTensor, %asyncToken_3 = gpu.create_dn_tensor async [%asyncToken_2] %memref_0, %arg0 : index into memref<?xf64>
    %bufferSz, %asyncToken_4 = gpu.spmv_buffer_size async [%asyncToken_3] %spmat, %dnTensor, %dnTensor into f64
    %1 = gpu.spmv async [%asyncToken_4] %spmat, %dnTensor, %dnTensor, %memref_0 : memref<?xf64> into f64
    %2 = gpu.destroy_sp_mat async [%1] %spmat
    %3 = gpu.destroy_dn_tensor async [%2] %dnTensor
    gpu.wait [%3]
    return
  }
  func.func @matmul(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xindex>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf64>
    %spmat, %asyncToken_2 = gpu.create_csr async [%asyncToken_1] %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %dnTensor, %asyncToken_3 = gpu.create_dn_tensor async [%asyncToken_2] %memref_0, %arg0, %arg0 : index, index into memref<?xf64>
    %bufferSzs, %asyncToken_4 = gpu.spmm_buffer_size async [%asyncToken_3] %spmat, %dnTensor, %dnTensor : index into f64
    %1 = gpu.spmm async [%asyncToken_4] %spmat, %dnTensor, %dnTensor, %memref_0 : memref<?xf64> into f64
    %2 = gpu.destroy_sp_mat async [%1] %spmat
    %3 = gpu.destroy_dn_tensor async [%2] %dnTensor
    gpu.wait [%3]
    return
  }
  func.func @spgemm(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xindex>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf32>
    %spmat, %asyncToken_2 = gpu.create_csr async [%asyncToken_1] %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %spmat_3, %asyncToken_4 = gpu.create_csr async [%asyncToken_2] %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %spmat_5, %asyncToken_6 = gpu.create_csr async [%asyncToken_4] %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %desc, %asyncToken_7 = gpu.spgemm_create_descr async [%asyncToken_6]
    %alloc = memref.alloc() : memref<0xi8>
    %c0 = arith.constant 0 : index
    %bufferSzNew, %asyncToken_8 = gpu.spgemm_work_estimation_or_compute async [%asyncToken_7]{WORK_ESTIMATION} %spmat, %spmat_3, %spmat_5, %desc, %c0, %alloc : f32 into memref<0xi8>
    %bufferSzNew_9, %asyncToken_10 = gpu.spgemm_work_estimation_or_compute async [%asyncToken_8]{COMPUTE} %spmat, %spmat_3, %spmat_5, %desc, %c0, %alloc : f32 into memref<0xi8>
    %rows, %cols, %nnz, %asyncToken_11 = gpu.spmat_get_size async [%asyncToken_10] %spmat_5
    %1 = gpu.set_csr_pointers async [%asyncToken_10] %spmat_5, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf32>
    %2 = gpu.spgemm_copy async [%1] %spmat, %spmat_3, %spmat_5, %desc : f32
    %3 = gpu.spgemm_destroy_descr async [%2] %desc
    %4 = gpu.destroy_sp_mat async [%3] %spmat
    %5 = gpu.destroy_sp_mat async [%4] %spmat_3
    %6 = gpu.destroy_sp_mat async [%5] %spmat_5
    gpu.wait [%6]
    return
  }
  func.func @sddmm(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xindex>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf64>
    %spmat, %asyncToken_2 = gpu.create_csr async [%asyncToken_1] %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %dnTensor, %asyncToken_3 = gpu.create_dn_tensor async [%asyncToken_2] %memref_0, %arg0, %arg0 : index, index into memref<?xf64>
    %bufferSz, %asyncToken_4 = gpu.sddmm_buffer_size async [%asyncToken_3] %dnTensor, %dnTensor, %spmat into f64
    %1 = gpu.sddmm async [%asyncToken_4] %dnTensor, %dnTensor, %spmat, %memref_0 : memref<?xf64> into f64
    %2 = gpu.destroy_sp_mat async [%1] %spmat
    %3 = gpu.destroy_dn_tensor async [%2] %dnTensor
    gpu.wait [%3]
    return
  }
  func.func @csc_and_bsr(%arg0: index) {
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] (%arg0) : memref<?xindex>
    %memref_0, %asyncToken_1 = gpu.alloc async [%asyncToken] (%arg0) : memref<?xf64>
    %spmat, %asyncToken_2 = gpu.create_csc async [%asyncToken_1] %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %spmat_3, %asyncToken_4 = gpu.create_bsr async [%asyncToken_2] %arg0, %arg0, %arg0, %arg0, %arg0, %memref, %memref, %memref_0 : memref<?xindex>, memref<?xindex>, memref<?xf64>
    %1 = gpu.destroy_sp_mat async [%asyncToken_4] %spmat
    %2 = gpu.destroy_sp_mat async [%1] %spmat_3
    gpu.wait [%2]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "matvec"}> ({
  ^bb0(%arg4: index):
    %43 = "gpu.wait"() : () -> !gpu.async.token
    %44:2 = "gpu.alloc"(%43, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xindex>, !gpu.async.token)
    %45:2 = "gpu.alloc"(%44#1, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf64>, !gpu.async.token)
    %46:2 = "gpu.create_coo"(%45#1, %arg4, %arg4, %arg4, %44#0, %44#0, %45#0) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %47:2 = "gpu.create_dn_tensor"(%46#1, %45#0, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (!gpu.async.token, memref<?xf64>, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %48:2 = "gpu.spmv_buffer_size"(%47#1, %46#0, %47#0, %47#0) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, !gpu.async.token)
    %49 = "gpu.spmv"(%48#1, %46#0, %47#0, %47#0, %45#0) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> !gpu.async.token
    %50 = "gpu.destroy_sp_mat"(%49, %46#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %51 = "gpu.destroy_dn_tensor"(%50, %47#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%51) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "matmul"}> ({
  ^bb0(%arg3: index):
    %34 = "gpu.wait"() : () -> !gpu.async.token
    %35:2 = "gpu.alloc"(%34, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xindex>, !gpu.async.token)
    %36:2 = "gpu.alloc"(%35#1, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf64>, !gpu.async.token)
    %37:2 = "gpu.create_csr"(%36#1, %arg3, %arg3, %arg3, %35#0, %35#0, %36#0) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %38:2 = "gpu.create_dn_tensor"(%37#1, %36#0, %arg3, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf64>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %39:2 = "gpu.spmm_buffer_size"(%38#1, %37#0, %38#0, %38#0) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, resultSegmentSizes = array<i32: 1, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle) -> (index, !gpu.async.token)
    %40 = "gpu.spmm"(%39#1, %37#0, %38#0, %38#0, %36#0) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (!gpu.async.token, !gpu.sparse.spmat_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, memref<?xf64>) -> !gpu.async.token
    %41 = "gpu.destroy_sp_mat"(%40, %37#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %42 = "gpu.destroy_dn_tensor"(%41, %38#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%42) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "spgemm"}> ({
  ^bb0(%arg2: index):
    %16 = "gpu.wait"() : () -> !gpu.async.token
    %17:2 = "gpu.alloc"(%16, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xindex>, !gpu.async.token)
    %18:2 = "gpu.alloc"(%17#1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf32>, !gpu.async.token)
    %19:2 = "gpu.create_csr"(%18#1, %arg2, %arg2, %arg2, %17#0, %17#0, %18#0) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf32>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %20:2 = "gpu.create_csr"(%19#1, %arg2, %arg2, %arg2, %17#0, %17#0, %18#0) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf32>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %21:2 = "gpu.create_csr"(%20#1, %arg2, %arg2, %arg2, %17#0, %17#0, %18#0) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf32>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %22:2 = "gpu.spgemm_create_descr"(%21#1) : (!gpu.async.token) -> (!gpu.sparse.spgemmop_handle, !gpu.async.token)
    %23 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<0xi8>
    %24 = "arith.constant"() <{value = 0 : index}> : () -> index
    %25:2 = "gpu.spgemm_work_estimation_or_compute"(%22#1, %22#0, %19#0, %20#0, %21#0, %24, %23) <{computeType = f32, kind = #gpu<spgemm_work_estimation_or_compute_kind WORK_ESTIMATION>, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, index, memref<0xi8>) -> (index, !gpu.async.token)
    %26:2 = "gpu.spgemm_work_estimation_or_compute"(%25#1, %22#0, %19#0, %20#0, %21#0, %24, %23) <{computeType = f32, kind = #gpu<spgemm_work_estimation_or_compute_kind COMPUTE>, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, index, memref<0xi8>) -> (index, !gpu.async.token)
    %27:4 = "gpu.spmat_get_size"(%26#1, %21#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> (index, index, index, !gpu.async.token)
    %28 = "gpu.set_csr_pointers"(%26#1, %21#0, %17#0, %17#0, %18#0) : (!gpu.async.token, !gpu.sparse.spmat_handle, memref<?xindex>, memref<?xindex>, memref<?xf32>) -> !gpu.async.token
    %29 = "gpu.spgemm_copy"(%28, %22#0, %19#0, %20#0, %21#0) <{computeType = f32, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.spgemmop_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %30 = "gpu.spgemm_destroy_descr"(%29, %22#0) : (!gpu.async.token, !gpu.sparse.spgemmop_handle) -> !gpu.async.token
    %31 = "gpu.destroy_sp_mat"(%30, %19#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %32 = "gpu.destroy_sp_mat"(%31, %20#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %33 = "gpu.destroy_sp_mat"(%32, %21#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    "gpu.wait"(%33) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "sddmm"}> ({
  ^bb0(%arg1: index):
    %7 = "gpu.wait"() : () -> !gpu.async.token
    %8:2 = "gpu.alloc"(%7, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xindex>, !gpu.async.token)
    %9:2 = "gpu.alloc"(%8#1, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf64>, !gpu.async.token)
    %10:2 = "gpu.create_csr"(%9#1, %arg1, %arg1, %arg1, %8#0, %8#0, %9#0) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %11:2 = "gpu.create_dn_tensor"(%10#1, %9#0, %arg1, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 2>}> : (!gpu.async.token, memref<?xf64>, index, index) -> (!gpu.sparse.dntensor_handle, !gpu.async.token)
    %12:2 = "gpu.sddmm_buffer_size"(%11#1, %11#0, %11#0, %10#0) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spmat_handle) -> (index, !gpu.async.token)
    %13 = "gpu.sddmm"(%12#1, %11#0, %11#0, %10#0, %9#0) <{computeType = f64, modeA = #gpu<mat_transpose_mode NON_TRANSPOSE>, modeB = #gpu<mat_transpose_mode NON_TRANSPOSE>}> : (!gpu.async.token, !gpu.sparse.dntensor_handle, !gpu.sparse.dntensor_handle, !gpu.sparse.spmat_handle, memref<?xf64>) -> !gpu.async.token
    %14 = "gpu.destroy_sp_mat"(%13, %10#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %15 = "gpu.destroy_dn_tensor"(%14, %11#0) : (!gpu.async.token, !gpu.sparse.dntensor_handle) -> !gpu.async.token
    "gpu.wait"(%15) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> (), sym_name = "csc_and_bsr"}> ({
  ^bb0(%arg0: index):
    %0 = "gpu.wait"() : () -> !gpu.async.token
    %1:2 = "gpu.alloc"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xindex>, !gpu.async.token)
    %2:2 = "gpu.alloc"(%1#1, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (!gpu.async.token, index) -> (memref<?xf64>, !gpu.async.token)
    %3:2 = "gpu.create_csc"(%2#1, %arg0, %arg0, %arg0, %1#0, %1#0, %2#0) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %4:2 = "gpu.create_bsr"(%3#1, %arg0, %arg0, %arg0, %arg0, %arg0, %1#0, %1#0, %2#0) : (!gpu.async.token, index, index, index, index, index, memref<?xindex>, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    %5 = "gpu.destroy_sp_mat"(%4#1, %3#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    %6 = "gpu.destroy_sp_mat"(%5, %4#0) : (!gpu.async.token, !gpu.sparse.spmat_handle) -> !gpu.async.token
    "gpu.wait"(%6) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept gpu_dialect_cover_1 {
            input: r#"// Tests memref bare pointer lowering convention both host side and kernel-side;
// this works for only statically shaped memrefs.
// Similar to the wmma-matmul-f32 but but with the memref bare pointer lowering convention.
// This test also uses gpu.memcpy operations (instead of gpu.host_register).

func.func @main() {
  %h0 = memref.alloc() : memref<16x16xf16>
  %h_out = memref.alloc() : memref<16x16xf32>

  %f1 = arith.constant 1.0e+00 : f16
  %f0 = arith.constant 0.0e+00 : f32
  %c0 = arith.constant 0 : index
  %c16 = arith.constant 16 : index
  %c32 = arith.constant 32 : index
  %c1 = arith.constant 1 : index

  // Initialize the Input matrix with ones.
  scf.for %arg0 = %c0 to %c16 step %c1 {
    scf.for %arg1 = %c0 to %c16 step %c1 {
      memref.store %f1, %h0[%arg0, %arg1] : memref<16x16xf16>
    }
  }
  // Initialize the accumulator matrix with zeros.
  scf.for %arg0 = %c0 to %c16 step %c1 {
    scf.for %arg1 = %c0 to %c16 step %c1 {
      memref.store %f0, %h_out[%arg0, %arg1] : memref<16x16xf32>
    }
  }

  %token = gpu.wait async
  %0, %t0 = gpu.alloc async [%token] () : memref<16x16xf16>
  %out, %t1 = gpu.alloc async [%token]() : memref<16x16xf32>
  // Copy from host to device.
  %x = gpu.memcpy async [%token] %0, %h0 : memref<16x16xf16>, memref<16x16xf16>
  %y = gpu.memcpy async [%token] %out, %h_out : memref<16x16xf32>, memref<16x16xf32>

  gpu.launch blocks(%bx, %by, %bz) in (%grid_x = %c1, %grid_y = %c1, %grid_z = %c1)
             threads(%tx, %ty, %tz) in (%block_x = %c32, %block_y = %c1, %block_z = %c1) {
    %A = gpu.subgroup_mma_load_matrix %0[%c0, %c0] {leadDimension = 16 : index} : memref<16x16xf16> -> !gpu.mma_matrix<16x16xf16, "AOp">
    %B = gpu.subgroup_mma_load_matrix %0[%c0, %c0] {leadDimension = 16 : index} : memref<16x16xf16> -> !gpu.mma_matrix<16x16xf16, "BOp">
    %C = gpu.subgroup_mma_load_matrix %out[%c0, %c0] {leadDimension = 16 : index} : memref<16x16xf32> -> !gpu.mma_matrix<16x16xf32, "COp">

    %R = gpu.subgroup_mma_compute %A, %B, %C : !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp"> -> !gpu.mma_matrix<16x16xf32, "COp">

    gpu.subgroup_mma_store_matrix %R, %out[%c0, %c0] {leadDimension = 16 : index}: !gpu.mma_matrix<16x16xf32, "COp">, memref<16x16xf32>
    // Memref print utilities use unranked memrefs. We can't use bare pointer lowering
    // with them. We simply test for successful execution.
    gpu.printf "Success\n"
    gpu.terminator
  }
  %z = gpu.dealloc async [%token] %0 : memref<16x16xf16>
  %w = gpu.dealloc async [%token] %out : memref<16x16xf32>
  gpu.wait [%token]
  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %alloc = memref.alloc() : memref<16x16xf16>
    %alloc_0 = memref.alloc() : memref<16x16xf32>
    %cst = arith.constant 1.000000e+00 : f16
    %cst_1 = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %c16 = arith.constant 16 : index
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    scf.for %arg0 = %c0 to %c16 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %cst, %alloc[%arg0, %arg1] : memref<16x16xf16>
      }
    }
    scf.for %arg0 = %c0 to %c16 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %cst_1, %alloc_0[%arg0, %arg1] : memref<16x16xf32>
      }
    }
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] () : memref<16x16xf16>
    %memref_2, %asyncToken_3 = gpu.alloc async [%0] () : memref<16x16xf32>
    %1 = gpu.memcpy async [%0] %memref, %alloc : memref<16x16xf16>, memref<16x16xf16>
    %2 = gpu.memcpy async [%0] %memref_2, %alloc_0 : memref<16x16xf32>, memref<16x16xf32>
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %c32, %arg10 = %c1, %arg11 = %c1) {
      %5 = gpu.subgroup_mma_load_matrix %memref[%c0, %c0] {leadDimension = 16 : index} : memref<16x16xf16> -> !gpu.mma_matrix<16x16xf16, "AOp">
      %6 = gpu.subgroup_mma_load_matrix %memref[%c0, %c0] {leadDimension = 16 : index} : memref<16x16xf16> -> !gpu.mma_matrix<16x16xf16, "BOp">
      %7 = gpu.subgroup_mma_load_matrix %memref_2[%c0, %c0] {leadDimension = 16 : index} : memref<16x16xf32> -> !gpu.mma_matrix<16x16xf32, "COp">
      %8 = gpu.subgroup_mma_compute %5, %6, %7 : !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp"> -> !gpu.mma_matrix<16x16xf32, "COp">
      gpu.subgroup_mma_store_matrix %8, %memref_2[%c0, %c0] {leadDimension = 16 : index} : !gpu.mma_matrix<16x16xf32, "COp">, memref<16x16xf32>
      gpu.printf "Success\0A"
      gpu.terminator
    }
    %3 = gpu.dealloc async [%0] %memref : memref<16x16xf16>
    %4 = gpu.dealloc async [%0] %memref_2 : memref<16x16xf32>
    gpu.wait [%0]
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf32>
    %2 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "arith.constant"() <{value = 16 : index}> : () -> index
    %6 = "arith.constant"() <{value = 32 : index}> : () -> index
    %7 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%4, %5, %7) ({
    ^bb0(%arg14: index):
      "scf.for"(%4, %5, %7) ({
      ^bb0(%arg15: index):
        "memref.store"(%2, %0, %arg14, %arg15) : (f16, memref<16x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%4, %5, %7) ({
    ^bb0(%arg12: index):
      "scf.for"(%4, %5, %7) ({
      ^bb0(%arg13: index):
        "memref.store"(%3, %1, %arg12, %arg13) : (f32, memref<16x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %8 = "gpu.wait"() : () -> !gpu.async.token
    %9:2 = "gpu.alloc"(%8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<16x16xf16>, !gpu.async.token)
    %10:2 = "gpu.alloc"(%8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<16x16xf32>, !gpu.async.token)
    %11 = "gpu.memcpy"(%8, %9#0, %0) : (!gpu.async.token, memref<16x16xf16>, memref<16x16xf16>) -> !gpu.async.token
    %12 = "gpu.memcpy"(%8, %10#0, %1) : (!gpu.async.token, memref<16x16xf32>, memref<16x16xf32>) -> !gpu.async.token
    "gpu.launch"(%7, %7, %7, %6, %7, %7) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      %15 = "gpu.subgroup_mma_load_matrix"(%9#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "AOp">
      %16 = "gpu.subgroup_mma_load_matrix"(%9#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "BOp">
      %17 = "gpu.subgroup_mma_load_matrix"(%10#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf32>, index, index) -> !gpu.mma_matrix<16x16xf32, "COp">
      %18 = "gpu.subgroup_mma_compute"(%15, %16, %17) : (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf32, "COp">) -> !gpu.mma_matrix<16x16xf32, "COp">
      "gpu.subgroup_mma_store_matrix"(%18, %10#0, %4, %4) <{leadDimension = 16 : index}> : (!gpu.mma_matrix<16x16xf32, "COp">, memref<16x16xf32>, index, index) -> ()
      "gpu.printf"() <{format = "Success\0A"}> : () -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    %13 = "gpu.dealloc"(%8, %9#0) : (!gpu.async.token, memref<16x16xf16>) -> !gpu.async.token
    %14 = "gpu.dealloc"(%8, %10#0) : (!gpu.async.token, memref<16x16xf32>) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_2 {
            input: r#"module attributes {gpu.container_module} {
  func.func @main() {
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c4 = arith.constant 4 : index    
    gpu.launch_func  @gpumodule::@kernel_cluster clusters in(%c2,%c2,%c1)  blocks in (%c4, %c4, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @gpumodule {
    gpu.func @kernel_cluster() kernel attributes {gpu.known_block_size = array<i32: 1, 1, 1>, gpu.known_grid_size = array<i32: 4, 4, 1>} {
      %cidX = gpu.cluster_id x
      %cidY = gpu.cluster_id y
      %cidZ = gpu.cluster_id z
      %cdimX = gpu.cluster_dim_blocks x
      %cdimY = gpu.cluster_dim_blocks y
      %cdimZ = gpu.cluster_dim_blocks z
      %bidX = gpu.block_id x
      %bidY = gpu.block_id y
      %bidZ = gpu.block_id z
      %cidX_i32 = index.casts %cidX : index to i32
      %cidY_i32 = index.casts %cidY : index to i32
      %cidZ_i32 = index.casts %cidZ : index to i32
      %cdimX_i32 = index.casts %cdimX : index to i32
      %cdimY_i32 = index.casts %cdimY : index to i32
      %cdimZ_i32 = index.casts %cdimZ : index to i32
      %bidX_i32 = index.casts %bidX : index to i32
      %bidY_i32 = index.casts %bidY : index to i32
      %bidZ_i32 = index.casts %bidZ : index to i32

      %c3 = arith.constant 3 : index
      %cnd1 =  arith.cmpi eq, %bidX, %c3 : index
      %cnd2 =  arith.cmpi eq, %bidY, %c3 : index
      scf.if %cnd1 {
        scf.if %cnd2 {
          gpu.printf "clusterIdx: (%d, %d, %d) in Cluster Dimension: (%d, %d, %d) blockIdx: (%d, %d, %d) \n",
            %cidX_i32,
            %cidY_i32,
            %cidZ_i32,
            %cdimX_i32,
            %cdimY_i32,
            %cdimZ_i32,
            %bidX_i32,
            %bidY_i32,
            %bidZ_i32      
            : 
            i32, i32, i32, i32, i32, i32, i32, i32, i32
        }
      }
      
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @main() {
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c4 = arith.constant 4 : index
    gpu.launch_func  @gpumodule::@kernel_cluster clusters in (%c2, %c2, %c1) blocks in (%c4, %c4, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @gpumodule {
    gpu.func @kernel_cluster() kernel attributes {gpu.known_block_size = array<i32: 1, 1, 1>, gpu.known_grid_size = array<i32: 4, 4, 1>} {
      %cluster_id_x = gpu.cluster_id x
      %cluster_id_y = gpu.cluster_id y
      %cluster_id_z = gpu.cluster_id z
      %cluster_dim_blocks_x = gpu.cluster_dim_blocks x
      %cluster_dim_blocks_y = gpu.cluster_dim_blocks y
      %cluster_dim_blocks_z = gpu.cluster_dim_blocks z
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %block_id_z = gpu.block_id z
      %0 = index.casts %cluster_id_x : index to i32
      %1 = index.casts %cluster_id_y : index to i32
      %2 = index.casts %cluster_id_z : index to i32
      %3 = index.casts %cluster_dim_blocks_x : index to i32
      %4 = index.casts %cluster_dim_blocks_y : index to i32
      %5 = index.casts %cluster_dim_blocks_z : index to i32
      %6 = index.casts %block_id_x : index to i32
      %7 = index.casts %block_id_y : index to i32
      %8 = index.casts %block_id_z : index to i32
      %c3 = arith.constant 3 : index
      %9 = arith.cmpi eq, %block_id_x, %c3 : index
      %10 = arith.cmpi eq, %block_id_y, %c3 : index
      scf.if %9 {
        scf.if %10 {
          gpu.printf "clusterIdx: (%d, %d, %d) in Cluster Dimension: (%d, %d, %d) blockIdx: (%d, %d, %d) \0A", %0, %1, %2, %3, %4, %5, %6, %7, %8 : i32, i32, i32, i32, i32, i32, i32, i32, i32
        }
      }
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %21 = "arith.constant"() <{value = 1 : index}> : () -> index
    %22 = "arith.constant"() <{value = 2 : index}> : () -> index
    %23 = "arith.constant"() <{value = 4 : index}> : () -> index
    "gpu.launch_func"(%23, %23, %21, %21, %21, %21, %22, %22, %21) <{kernel = @gpumodule::@kernel_cluster, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0>}> : (index, index, index, index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "gpumodule"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.cluster_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.cluster_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.cluster_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %7 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %8 = "gpu.block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %9 = "index.casts"(%0) : (index) -> i32
      %10 = "index.casts"(%1) : (index) -> i32
      %11 = "index.casts"(%2) : (index) -> i32
      %12 = "index.casts"(%3) : (index) -> i32
      %13 = "index.casts"(%4) : (index) -> i32
      %14 = "index.casts"(%5) : (index) -> i32
      %15 = "index.casts"(%6) : (index) -> i32
      %16 = "index.casts"(%7) : (index) -> i32
      %17 = "index.casts"(%8) : (index) -> i32
      %18 = "arith.constant"() <{value = 3 : index}> : () -> index
      %19 = "arith.cmpi"(%6, %18) <{predicate = 0 : i64}> : (index, index) -> i1
      %20 = "arith.cmpi"(%7, %18) <{predicate = 0 : i64}> : (index, index) -> i1
      "scf.if"(%19) ({
        "scf.if"(%20) ({
          "gpu.printf"(%9, %10, %11, %12, %13, %14, %15, %16, %17) <{format = "clusterIdx: (%d, %d, %d) in Cluster Dimension: (%d, %d, %d) blockIdx: (%d, %d, %d) \0A"}> : (i32, i32, i32, i32, i32, i32, i32, i32, i32) -> ()
          "scf.yield"() : () -> ()
        }, {
        }) : (i1) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "gpu.return"() : () -> ()
    }) {gpu.known_block_size = array<i32: 1, 1, 1>, gpu.known_grid_size = array<i32: 4, 4, 1>, sym_name = "kernel_cluster"} : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept gpu_dialect_cover_3 {
            input: r#"// This does 3 TMA loads with 128B Swizzling : 
//    TMA Load: Matrix-A[0:128][0:64]
//    TMA Load: Matrix-B[0:64][0:64]
//    TMA Load: Matrix-B[64:128][0:64]

// Test swizzling with TMA load
// 128B Swizzle Each numbered cell is 16 byte 
// |-------------------------------|
// | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 
// | 1 | 0 | 3 | 2 | 5 | 4 | 7 | 6 |
// | 2 | 3 | 0 | 1 | 6 | 7 | 4 | 5 |
// | 3 | 2 | 1 | 0 | 7 | 6 | 5 | 4 | 
// | 4 | 5 | 6 | 7 | 0 | 1 | 2 | 3 |
// | 5 | 4 | 7 | 6 | 1 | 0 | 3 | 2 | 
// | 6 | 7 | 4 | 5 | 2 | 3 | 0 | 1 |
// |-------------------------------| 
// | ... pattern repeats ...       |
// |-------------------------------|


!barrierType = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tokenType = !nvgpu.mbarrier.token

!lhs = memref<128x64xf16>
!shmemlhs = memref<128x64xf16, 3>
!lhsTensorMap = !nvgpu.tensormap.descriptor<tensor = !shmemlhs, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>

!rhs = memref<64x128xf16>
!shmemrhs = memref<64x128xf16, 3>
!rhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>

module @mymod {
  func.func private @printMemrefF32(memref<*xf32>)
  llvm.func @printf(!llvm.ptr, ...) -> i32
  func.func @main() {
    %c32768 = arith.constant 32768 : index
    %c-1_i32 = arith.constant -1 : i32
    %c10000000 = arith.constant 10000000 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    %c32 = arith.constant 32 : index
    %c01 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c8 = arith.constant 8 : index
    
    // Step 1. Allocate host data and initialize it.
    %lhs = memref.alloc() : !lhs
    %rhs = memref.alloc() : !rhs
    %lhs32 = memref.alloc() : memref<128x64xf32>
    %rhs32 = memref.alloc() : memref<64x128xf32>
    scf.for %i = %c01 to %c64 step %c1 {
      scf.for %j = %c01 to %c128 step %c1 {
        %v0 = arith.muli %i, %c128 : index
        %v00 = arith.addi %v0, %j : index     
        %v01 = arith.divui %v00, %c8 : index 
        %v2 = arith.index_cast %v01 : index to i32
        %vR = arith.sitofp %v2 : i32 to f16      
        memref.store %vR, %rhs[%i, %j] : !rhs      
        %vR32 = arith.extf %vR : f16 to f32      
        memref.store %vR32, %rhs32[%i, %j] : memref<64x128xf32>      
        %b0 = arith.muli %j, %c64 : index
        %b00 = arith.addi %b0, %i : index
        %b01 = arith.divui %b00, %c8 : index
        %v1 = arith.index_cast %b01 : index to i32
        %vL = arith.sitofp %v1 : i32 to f16
        memref.store %vL, %lhs[%j, %i] : !lhs
        %vL32 = arith.extf %vL : f16 to f32
        memref.store %vL32, %lhs32[%j, %i] : memref<128x64xf32>
      }
    }
    
    // Step 2. Copy host to device
    %0 = gpu.wait async
    %d_glbmem_lhs, %asyncToken = gpu.alloc async [%0] () : !lhs
    %d_glbmem_rhs, %asyncToken_2 = gpu.alloc async [%0] () : !rhs
    %1 = gpu.memcpy async [%0] %d_glbmem_lhs, %lhs : !lhs, !lhs
    %2 = gpu.memcpy async [%0] %d_glbmem_rhs, %rhs : !rhs, !rhs
    
    // Step 3. Create TMA tensor descriptor
    %d_lhs_unranked = memref.cast %d_glbmem_lhs :!lhs  to memref<*xf16>
    %d_rhs_unranked = memref.cast %d_glbmem_rhs :!rhs  to memref<*xf16>

    %d_lhsTensorMap = nvgpu.tma.create.descriptor %d_lhs_unranked box[%c128, %c64] : memref<*xf16> -> !lhsTensorMap
    %d_rhsTensorMap = nvgpu.tma.create.descriptor %d_rhs_unranked box[%c64, %c64] : memref<*xf16> -> !rhsTensorMap
    %c32768_i32 = arith.constant 32768 : i32

    // Step 4. Launch a GPU kernel
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %c128, %arg10 = %c1, %arg11 = %c1) dynamic_shared_memory_size %c32768_i32 {
      %5 = gpu.block_dim x
      %6 = gpu.thread_id x
      %c0 = arith.constant 0 : index
      %txcount = arith.constant 32768 : index     
      %c24576 = arith.constant 24576 : index
      %c16384 = arith.constant 16384 : index
      %dynsmem = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %lhsSlice = memref.view %dynsmem[%c01][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
      %rhsSlice = memref.view %dynsmem[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x128xf16, #gpu.address_space<workgroup>>
      %halfFirst = memref.view %dynsmem[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      %halfSecond = memref.view %dynsmem[%c24576][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
    
      // Step 5. Initialize the mbarrier
      %9 = nvgpu.mbarrier.create -> !barrierType
      nvgpu.mbarrier.init %9[%c0], %5 : !barrierType
      %10 = arith.cmpi eq, %6, %c0 : index
      
      // Step 6. First thread does TMA load
      scf.if %10 {
        gpu.printf "[GPU] TMA SIZE %d\0A", %c32768 : index
        nvgpu.tma.async.load %d_lhsTensorMap[%c0, %c0], %9[%c0] to %lhsSlice : !lhsTensorMap, !barrierType -> memref<128x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %d_rhsTensorMap[%c0, %c0], %9[%c0] to %halfFirst : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %d_rhsTensorMap[%c64, %c0], %9[%c0] to %halfSecond : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.mbarrier.arrive.expect_tx %9[%c0], %c32768 : !barrierType
      } else {
        nvgpu.mbarrier.arrive.expect_tx %9[%c0], %c0 : !barrierType
      }

      // Step 7. Wait until TMA is done
      %phase_c0 = arith.constant 0 : i1
      nvgpu.mbarrier.try_wait.parity %9[%c0], %phase_c0, %c10000000 : !barrierType

      // Step 8. Print loaded data in 128b swizzled
      scf.if %10 {        
        gpu.printf "===--- Matrix B ---=== %d \n", %c-1_i32 : i32
        scf.for %ii = %c0 to %c64 step %c1 {
          scf.for %j = %c0 to %c128 step %c1 {
            %lhs0 = memref.load %rhsSlice[%ii, %j] : memref<64x128xf16, #gpu.address_space<workgroup>>
            %lhs032 = arith.extf %lhs0: f16 to f32
            gpu.printf "%.0f,   ", %lhs032 : f32
          }
          gpu.printf "%d\n", %c-1_i32 : i32
        }
        gpu.printf "===----------------=== %d \n", %c-1_i32 : i32
      }
      gpu.barrier
      gpu.terminator
    }
    return
  }
}
"#,
            custom: r#"module @mymod {
  func.func private @printMemrefF32(memref<*xf32>)
  llvm.func @printf(!llvm.ptr, ...) -> i32
  func.func @main() {
    %c32768 = arith.constant 32768 : index
    %c-1_i32 = arith.constant -1 : i32
    %c10000000 = arith.constant 10000000 : index
    %c64 = arith.constant 64 : index
    %c1 = arith.constant 1 : index
    %c32 = arith.constant 32 : index
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    %c8 = arith.constant 8 : index
    %alloc = memref.alloc() : memref<128x64xf16>
    %alloc_0 = memref.alloc() : memref<64x128xf16>
    %alloc_1 = memref.alloc() : memref<128x64xf32>
    %alloc_2 = memref.alloc() : memref<64x128xf32>
    scf.for %arg0 = %c0 to %c64 step %c1 {
      scf.for %arg1 = %c0 to %c128 step %c1 {
        %5 = arith.muli %arg0, %c128 : index
        %6 = arith.addi %5, %arg1 : index
        %7 = arith.divui %6, %c8 : index
        %8 = arith.index_cast %7 : index to i32
        %9 = arith.sitofp %8 : i32 to f16
        memref.store %9, %alloc_0[%arg0, %arg1] : memref<64x128xf16>
        %10 = arith.extf %9 : f16 to f32
        memref.store %10, %alloc_2[%arg0, %arg1] : memref<64x128xf32>
        %11 = arith.muli %arg1, %c64 : index
        %12 = arith.addi %11, %arg0 : index
        %13 = arith.divui %12, %c8 : index
        %14 = arith.index_cast %13 : index to i32
        %15 = arith.sitofp %14 : i32 to f16
        memref.store %15, %alloc[%arg1, %arg0] : memref<128x64xf16>
        %16 = arith.extf %15 : f16 to f32
        memref.store %16, %alloc_1[%arg1, %arg0] : memref<128x64xf32>
      }
    }
    %0 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%0] () : memref<128x64xf16>
    %memref_3, %asyncToken_4 = gpu.alloc async [%0] () : memref<64x128xf16>
    %1 = gpu.memcpy async [%0] %memref, %alloc : memref<128x64xf16>, memref<128x64xf16>
    %2 = gpu.memcpy async [%0] %memref_3, %alloc_0 : memref<64x128xf16>, memref<64x128xf16>
    %cast = memref.cast %memref : memref<128x64xf16> to memref<*xf16>
    %cast_5 = memref.cast %memref_3 : memref<64x128xf16> to memref<*xf16>
    %3 = nvgpu.tma.create.descriptor %cast box[%c128, %c64] : memref<*xf16> -> <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    %4 = nvgpu.tma.create.descriptor %cast_5 box[%c64, %c64] : memref<*xf16> -> <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    %c32768_i32 = arith.constant 32768 : i32
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %c128, %arg10 = %c1, %arg11 = %c1) dynamic_shared_memory_size %c32768_i32 {
      %block_dim_x = gpu.block_dim x
      %thread_id_x = gpu.thread_id x
      %c0_6 = arith.constant 0 : index
      %c32768_7 = arith.constant 32768 : index
      %c24576 = arith.constant 24576 : index
      %c16384 = arith.constant 16384 : index
      %5 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %5[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
      %view_8 = memref.view %5[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x128xf16, #gpu.address_space<workgroup>>
      %view_9 = memref.view %5[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      %view_10 = memref.view %5[%c24576][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      %6 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>>
      nvgpu.mbarrier.init %6[%c0_6], %block_dim_x : <memorySpace = #gpu.address_space<workgroup>>
      %7 = arith.cmpi eq, %thread_id_x, %c0_6 : index
      scf.if %7 {
        gpu.printf "[GPU] TMA SIZE %d\0A", %c32768 : index
        nvgpu.tma.async.load %3[%c0_6, %c0_6], %6[%c0_6] to %view : <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<128x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %4[%c0_6, %c0_6], %6[%c0_6] to %view_9 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %4[%c64, %c0_6], %6[%c0_6] to %view_10 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.mbarrier.arrive.expect_tx %6[%c0_6], %c32768 : <memorySpace = #gpu.address_space<workgroup>>
      } else {
        nvgpu.mbarrier.arrive.expect_tx %6[%c0_6], %c0_6 : <memorySpace = #gpu.address_space<workgroup>>
      }
      %false = arith.constant false
      nvgpu.mbarrier.try_wait.parity %6[%c0_6], %false, %c10000000 : <memorySpace = #gpu.address_space<workgroup>>
      scf.if %7 {
        gpu.printf "===--- Matrix B ---=== %d \0A", %c-1_i32 : i32
        scf.for %arg12 = %c0_6 to %c64 step %c1 {
          scf.for %arg13 = %c0_6 to %c128 step %c1 {
            %8 = memref.load %view_8[%arg12, %arg13] : memref<64x128xf16, #gpu.address_space<workgroup>>
            %9 = arith.extf %8 : f16 to f32
            gpu.printf "%.0f,   ", %9 : f32
          }
          gpu.printf "%d\0A", %c-1_i32 : i32
        }
        gpu.printf "===----------------=== %d \0A", %c-1_i32 : i32
      }
      gpu.barrier
      gpu.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "mymod"}> ({
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr, ...)>, linkage = #llvm.linkage<external>, sym_name = "printf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 32768 : index}> : () -> index
    %1 = "arith.constant"() <{value = -1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 10000000 : index}> : () -> index
    %3 = "arith.constant"() <{value = 64 : index}> : () -> index
    %4 = "arith.constant"() <{value = 1 : index}> : () -> index
    %5 = "arith.constant"() <{value = 32 : index}> : () -> index
    %6 = "arith.constant"() <{value = 0 : index}> : () -> index
    %7 = "arith.constant"() <{value = 128 : index}> : () -> index
    %8 = "arith.constant"() <{value = 8 : index}> : () -> index
    %9 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x64xf16>
    %10 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<64x128xf16>
    %11 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x64xf32>
    %12 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<64x128xf32>
    "scf.for"(%6, %3, %4) ({
    ^bb0(%arg14: index):
      "scf.for"(%6, %7, %4) ({
      ^bb0(%arg15: index):
        %39 = "arith.muli"(%arg14, %7) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %40 = "arith.addi"(%39, %arg15) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %41 = "arith.divui"(%40, %8) : (index, index) -> index
        %42 = "arith.index_cast"(%41) : (index) -> i32
        %43 = "arith.sitofp"(%42) : (i32) -> f16
        "memref.store"(%43, %10, %arg14, %arg15) : (f16, memref<64x128xf16>, index, index) -> ()
        %44 = "arith.extf"(%43) : (f16) -> f32
        "memref.store"(%44, %12, %arg14, %arg15) : (f32, memref<64x128xf32>, index, index) -> ()
        %45 = "arith.muli"(%arg15, %3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %46 = "arith.addi"(%45, %arg14) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %47 = "arith.divui"(%46, %8) : (index, index) -> index
        %48 = "arith.index_cast"(%47) : (index) -> i32
        %49 = "arith.sitofp"(%48) : (i32) -> f16
        "memref.store"(%49, %9, %arg15, %arg14) : (f16, memref<128x64xf16>, index, index) -> ()
        %50 = "arith.extf"(%49) : (f16) -> f32
        "memref.store"(%50, %11, %arg15, %arg14) : (f32, memref<128x64xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %13 = "gpu.wait"() : () -> !gpu.async.token
    %14:2 = "gpu.alloc"(%13) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<128x64xf16>, !gpu.async.token)
    %15:2 = "gpu.alloc"(%13) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<64x128xf16>, !gpu.async.token)
    %16 = "gpu.memcpy"(%13, %14#0, %9) : (!gpu.async.token, memref<128x64xf16>, memref<128x64xf16>) -> !gpu.async.token
    %17 = "gpu.memcpy"(%13, %15#0, %10) : (!gpu.async.token, memref<64x128xf16>, memref<64x128xf16>) -> !gpu.async.token
    %18 = "memref.cast"(%14#0) : (memref<128x64xf16>) -> memref<*xf16>
    %19 = "memref.cast"(%15#0) : (memref<64x128xf16>) -> memref<*xf16>
    %20 = "nvgpu.tma.create.descriptor"(%18, %7, %3) : (memref<*xf16>, index, index) -> !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    %21 = "nvgpu.tma.create.descriptor"(%19, %3, %3) : (memref<*xf16>, index, index) -> !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
    %22 = "arith.constant"() <{value = 32768 : i32}> : () -> i32
    "gpu.launch"(%4, %4, %4, %7, %4, %4, %22) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      %23 = "gpu.block_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %24 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %25 = "arith.constant"() <{value = 0 : index}> : () -> index
      %26 = "arith.constant"() <{value = 32768 : index}> : () -> index
      %27 = "arith.constant"() <{value = 24576 : index}> : () -> index
      %28 = "arith.constant"() <{value = 16384 : index}> : () -> index
      %29 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %30 = "memref.view"(%29, %6) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x64xf16, #gpu.address_space<workgroup>>
      %31 = "memref.view"(%29, %28) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x128xf16, #gpu.address_space<workgroup>>
      %32 = "memref.view"(%29, %28) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
      %33 = "memref.view"(%29, %27) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
      %34 = "nvgpu.mbarrier.create"() : () -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
      "nvgpu.mbarrier.init"(%34, %23, %25) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> ()
      %35 = "arith.cmpi"(%24, %25) <{predicate = 0 : i64}> : (index, index) -> i1
      "scf.if"(%35) ({
        "gpu.printf"(%0) <{format = "[GPU] TMA SIZE %d\0A"}> : (index) -> ()
        "nvgpu.tma.async.load"(%30, %34, %20, %25, %25, %25) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<128x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "nvgpu.tma.async.load"(%32, %34, %21, %25, %25, %25) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "nvgpu.tma.async.load"(%33, %34, %21, %3, %25, %25) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "nvgpu.mbarrier.arrive.expect_tx"(%34, %0, %25) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> ()
        "scf.yield"() : () -> ()
      }, {
        "nvgpu.mbarrier.arrive.expect_tx"(%34, %25, %25) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (i1) -> ()
      %36 = "arith.constant"() <{value = false}> : () -> i1
      "nvgpu.mbarrier.try_wait.parity"(%34, %36, %2, %25) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, i1, index, index) -> ()
      "scf.if"(%35) ({
        "gpu.printf"(%1) <{format = "===--- Matrix B ---=== %d \0A"}> : (i32) -> ()
        "scf.for"(%25, %3, %4) ({
        ^bb0(%arg12: index):
          "scf.for"(%25, %7, %4) ({
          ^bb0(%arg13: index):
            %37 = "memref.load"(%31, %arg12, %arg13) : (memref<64x128xf16, #gpu.address_space<workgroup>>, index, index) -> f16
            %38 = "arith.extf"(%37) : (f16) -> f32
            "gpu.printf"(%38) <{format = "%.0f,   "}> : (f32) -> ()
            "scf.yield"() : () -> ()
          }) : (index, index, index) -> ()
          "gpu.printf"(%1) <{format = "%d\0A"}> : (i32) -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "gpu.printf"(%1) <{format = "===----------------=== %d \0A"}> : (i32) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "gpu.barrier"() <{scope = #gpu.barrier_scope<workgroup>}> : () -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_4 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.6,
    [Shader, CooperativeMatrixKHR, Float16, Int8],
    [SPV_KHR_storage_buffer_storage_class, SPV_KHR_cooperative_matrix]>,
    #spirv.resource_limits<>>} {

  gpu.module @kernels {
    gpu.func @gpu_wmma_load_op(%arg0 : memref<32x32xf16, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %i = arith.constant 16 : index
      %j = arith.constant 16 : index
      %0 = gpu.subgroup_mma_load_matrix %arg0[%i, %j] {leadDimension = 32 : index} :
        memref<32x32xf16, #spirv.storage_class<StorageBuffer>> -> !gpu.mma_matrix<16x16xf16, "COp">

      %1 = gpu.subgroup_mma_load_matrix %arg0[%i, %j] {leadDimension = 32 : index, transpose} :
        memref<32x32xf16, #spirv.storage_class<StorageBuffer>> -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.return
    }

    gpu.func @gpu_wmma_store_op(%arg0: memref<32x32xf16, #spirv.storage_class<StorageBuffer>>,
                                %arg1: !gpu.mma_matrix<16x16xf16, "COp">) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %i = arith.constant 16 : index
      %j = arith.constant 16 : index
      gpu.subgroup_mma_store_matrix %arg1, %arg0[%i,%j] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, #spirv.storage_class<StorageBuffer>>

      gpu.subgroup_mma_store_matrix %arg1, %arg0[%i,%j] {leadDimension = 32 : index, transpose} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_mma_op(%A: !gpu.mma_matrix<16x16xf16, "AOp">,
                              %B: !gpu.mma_matrix<16x16xf16, "BOp">,
                              %C: !gpu.mma_matrix<16x16xf16, "COp">,
                              %ptr: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %D = gpu.subgroup_mma_compute %A, %B, %C : !gpu.mma_matrix<16x16xf16, "AOp">,
                                                 !gpu.mma_matrix<16x16xf16, "BOp">
                                                 -> !gpu.mma_matrix<16x16xf16, "COp">

      %i = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %D, %ptr[%i,%i] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_signed_i8_mma_op(
      %A: !gpu.mma_matrix<16x16xsi8, "AOp">,
      %B: !gpu.mma_matrix<16x16xsi8, "BOp">,
      %C: !gpu.mma_matrix<16x16xi32, "COp">,
      %ptr: memref<16x16xi32, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %D = gpu.subgroup_mma_compute %A, %B, %C : !gpu.mma_matrix<16x16xsi8, "AOp">,
                                                 !gpu.mma_matrix<16x16xsi8, "BOp">
                                                 -> !gpu.mma_matrix<16x16xi32, "COp">
      %i = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %D, %ptr[%i, %i] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xi32, "COp">, memref<16x16xi32, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_constant_op(%ptr: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %cst = arith.constant 1.0 : f16
      %C = gpu.subgroup_mma_constant_matrix %cst : !gpu.mma_matrix<16x16xf16, "COp">

      %i = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %C, %ptr[%i,%i] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_extract_thread_local_op(%m: !gpu.mma_matrix<16x16xf32, "AOp">,
                                  %ptr: memref<16x16xf32, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c0 = arith.constant 0 : index
      %val = gpu.subgroup_mma_extract_thread_local %m[%c0] : !gpu.mma_matrix<16x16xf32, "AOp"> -> f32
      memref.store %val, %ptr[%c0, %c0] : memref<16x16xf32, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_insert_thread_local_op(%val: f16,
                                 %m: !gpu.mma_matrix<16x16xf16, "COp">,
                                 %ptr: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c0 = arith.constant 0 : index
      %s0 = gpu.subgroup_mma_insert_thread_local %val, %m[%c0] : f16, !gpu.mma_matrix<16x16xf16, "COp"> -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.subgroup_mma_store_matrix %s0, %ptr[%c0,%c0] {leadDimension = 16 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_elementwise_op_default(%A: !gpu.mma_matrix<16x16xf16, "COp">,
                                              %B: !gpu.mma_matrix<16x16xf16, "COp">,
                                              %ptr: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %C = gpu.subgroup_mma_elementwise addf %A, %B :
        (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %D = gpu.subgroup_mma_elementwise negatef %C :
        (!gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %E = gpu.subgroup_mma_elementwise divf %D, %A :
        (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %F = gpu.subgroup_mma_elementwise mulf %E, %A :
        (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %G = gpu.subgroup_mma_elementwise extf %F :
        (!gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf32, "COp">
      %H = gpu.subgroup_mma_elementwise truncf %G :
        (!gpu.mma_matrix<16x16xf32, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">

      %i = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %H, %ptr[%i,%i] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_elementwise_op_matrix_times_scalar(
      %A: !gpu.mma_matrix<16x16xf16, "COp">, %scalar: f16,
      %ptr: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %i = arith.constant 0 : index

      %B = gpu.subgroup_mma_constant_matrix %scalar : !gpu.mma_matrix<16x16xf16, "COp">
      %C = gpu.subgroup_mma_elementwise mulf %A, %B :
        (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.subgroup_mma_store_matrix %C, %ptr[%i,%i] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>

      %D = gpu.subgroup_mma_elementwise mulf %B, %C :
        (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.subgroup_mma_store_matrix %D, %ptr[%i,%i] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }

    gpu.func @gpu_wmma_elementwise_op_matrix_plus_scalar(
      %A : !gpu.mma_matrix<16x16xf16, "COp">, %scalar : f16,
      %ptr: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %i = arith.constant 0 : index

      %B = gpu.subgroup_mma_constant_matrix %scalar : !gpu.mma_matrix<16x16xf16, "COp">
      %C = gpu.subgroup_mma_elementwise addf %A, %B :
        (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">

      gpu.subgroup_mma_store_matrix %C, %ptr[%i,%i] {leadDimension = 32 : index} :
        !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float16, Int8], [SPV_KHR_storage_buffer_storage_class, SPV_KHR_cooperative_matrix]>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @gpu_wmma_load_op(%arg0: memref<32x32xf16, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      %0 = gpu.subgroup_mma_load_matrix %arg0[%c16, %c16_0] {leadDimension = 32 : index} : memref<32x32xf16, #spirv.storage_class<StorageBuffer>> -> !gpu.mma_matrix<16x16xf16, "COp">
      %1 = gpu.subgroup_mma_load_matrix %arg0[%c16, %c16_0] {leadDimension = 32 : index, transpose} : memref<32x32xf16, #spirv.storage_class<StorageBuffer>> -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.return
    }
    gpu.func @gpu_wmma_store_op(%arg0: memref<32x32xf16, #spirv.storage_class<StorageBuffer>>, %arg1: !gpu.mma_matrix<16x16xf16, "COp">) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c16 = arith.constant 16 : index
      %c16_0 = arith.constant 16 : index
      gpu.subgroup_mma_store_matrix %arg1, %arg0[%c16, %c16_0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, #spirv.storage_class<StorageBuffer>>
      gpu.subgroup_mma_store_matrix %arg1, %arg0[%c16, %c16_0] {leadDimension = 32 : index, transpose} : !gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_mma_op(%arg0: !gpu.mma_matrix<16x16xf16, "AOp">, %arg1: !gpu.mma_matrix<16x16xf16, "BOp">, %arg2: !gpu.mma_matrix<16x16xf16, "COp">, %arg3: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %0 = gpu.subgroup_mma_compute %arg0, %arg1, %arg2 : !gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp"> -> !gpu.mma_matrix<16x16xf16, "COp">
      %c0 = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %0, %arg3[%c0, %c0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_signed_i8_mma_op(%arg0: !gpu.mma_matrix<16x16xsi8, "AOp">, %arg1: !gpu.mma_matrix<16x16xsi8, "BOp">, %arg2: !gpu.mma_matrix<16x16xi32, "COp">, %arg3: memref<16x16xi32, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %0 = gpu.subgroup_mma_compute %arg0, %arg1, %arg2 : !gpu.mma_matrix<16x16xsi8, "AOp">, !gpu.mma_matrix<16x16xsi8, "BOp"> -> !gpu.mma_matrix<16x16xi32, "COp">
      %c0 = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %0, %arg3[%c0, %c0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xi32, "COp">, memref<16x16xi32, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_constant_op(%arg0: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %cst = arith.constant 1.000000e+00 : f16
      %0 = gpu.subgroup_mma_constant_matrix %cst : !gpu.mma_matrix<16x16xf16, "COp">
      %c0 = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %0, %arg0[%c0, %c0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_extract_thread_local_op(%arg0: !gpu.mma_matrix<16x16xf32, "AOp">, %arg1: memref<16x16xf32, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c0 = arith.constant 0 : index
      %0 = gpu.subgroup_mma_extract_thread_local %arg0[%c0] : !gpu.mma_matrix<16x16xf32, "AOp"> -> f32
      memref.store %0, %arg1[%c0, %c0] : memref<16x16xf32, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_insert_thread_local_op(%arg0: f16, %arg1: !gpu.mma_matrix<16x16xf16, "COp">, %arg2: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c0 = arith.constant 0 : index
      %0 = gpu.subgroup_mma_insert_thread_local %arg0, %arg1[%c0] : f16, !gpu.mma_matrix<16x16xf16, "COp"> -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.subgroup_mma_store_matrix %0, %arg2[%c0, %c0] {leadDimension = 16 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_elementwise_op_default(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: !gpu.mma_matrix<16x16xf16, "COp">, %arg2: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %0 = gpu.subgroup_mma_elementwise addf %arg0, %arg1 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %1 = gpu.subgroup_mma_elementwise negatef %0 : (!gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %2 = gpu.subgroup_mma_elementwise divf %1, %arg0 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %3 = gpu.subgroup_mma_elementwise mulf %2, %arg0 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %4 = gpu.subgroup_mma_elementwise extf %3 : (!gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf32, "COp">
      %5 = gpu.subgroup_mma_elementwise truncf %4 : (!gpu.mma_matrix<16x16xf32, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %c0 = arith.constant 0 : index
      gpu.subgroup_mma_store_matrix %5, %arg2[%c0, %c0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_elementwise_op_matrix_times_scalar(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: f16, %arg2: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c0 = arith.constant 0 : index
      %0 = gpu.subgroup_mma_constant_matrix %arg1 : !gpu.mma_matrix<16x16xf16, "COp">
      %1 = gpu.subgroup_mma_elementwise mulf %arg0, %0 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.subgroup_mma_store_matrix %1, %arg2[%c0, %c0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      %2 = gpu.subgroup_mma_elementwise mulf %0, %1 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.subgroup_mma_store_matrix %2, %arg2[%c0, %c0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
    gpu.func @gpu_wmma_elementwise_op_matrix_plus_scalar(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: f16, %arg2: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>} {
      %c0 = arith.constant 0 : index
      %0 = gpu.subgroup_mma_constant_matrix %arg1 : !gpu.mma_matrix<16x16xf16, "COp">
      %1 = gpu.subgroup_mma_elementwise addf %arg0, %0 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      gpu.subgroup_mma_store_matrix %1, %arg2[%c0, %c0] {leadDimension = 32 : index} : !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (memref<32x32xf16, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg25: memref<32x32xf16, #spirv.storage_class<StorageBuffer>>):
      %27 = "arith.constant"() <{value = 16 : index}> : () -> index
      %28 = "arith.constant"() <{value = 16 : index}> : () -> index
      %29 = "gpu.subgroup_mma_load_matrix"(%arg25, %27, %28) <{leadDimension = 32 : index}> : (memref<32x32xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> !gpu.mma_matrix<16x16xf16, "COp">
      %30 = "gpu.subgroup_mma_load_matrix"(%arg25, %27, %28) <{leadDimension = 32 : index, transpose}> : (memref<32x32xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> !gpu.mma_matrix<16x16xf16, "COp">
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_load_op"} : () -> ()
    "gpu.func"() <{function_type = (memref<32x32xf16, #spirv.storage_class<StorageBuffer>>, !gpu.mma_matrix<16x16xf16, "COp">) -> (), kernel}> ({
    ^bb0(%arg23: memref<32x32xf16, #spirv.storage_class<StorageBuffer>>, %arg24: !gpu.mma_matrix<16x16xf16, "COp">):
      %25 = "arith.constant"() <{value = 16 : index}> : () -> index
      %26 = "arith.constant"() <{value = 16 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%arg24, %arg23, %25, %26) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.subgroup_mma_store_matrix"(%arg24, %arg23, %25, %26) <{leadDimension = 32 : index, transpose}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<32x32xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_store_op"} : () -> ()
    "gpu.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg19: !gpu.mma_matrix<16x16xf16, "AOp">, %arg20: !gpu.mma_matrix<16x16xf16, "BOp">, %arg21: !gpu.mma_matrix<16x16xf16, "COp">, %arg22: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>):
      %23 = "gpu.subgroup_mma_compute"(%arg19, %arg20, %arg21) : (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %24 = "arith.constant"() <{value = 0 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%23, %arg22, %24, %24) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_mma_op"} : () -> ()
    "gpu.func"() <{function_type = (!gpu.mma_matrix<16x16xsi8, "AOp">, !gpu.mma_matrix<16x16xsi8, "BOp">, !gpu.mma_matrix<16x16xi32, "COp">, memref<16x16xi32, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg15: !gpu.mma_matrix<16x16xsi8, "AOp">, %arg16: !gpu.mma_matrix<16x16xsi8, "BOp">, %arg17: !gpu.mma_matrix<16x16xi32, "COp">, %arg18: memref<16x16xi32, #spirv.storage_class<StorageBuffer>>):
      %21 = "gpu.subgroup_mma_compute"(%arg15, %arg16, %arg17) : (!gpu.mma_matrix<16x16xsi8, "AOp">, !gpu.mma_matrix<16x16xsi8, "BOp">, !gpu.mma_matrix<16x16xi32, "COp">) -> !gpu.mma_matrix<16x16xi32, "COp">
      %22 = "arith.constant"() <{value = 0 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%21, %arg18, %22, %22) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xi32, "COp">, memref<16x16xi32, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_signed_i8_mma_op"} : () -> ()
    "gpu.func"() <{function_type = (memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg14: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>):
      %18 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
      %19 = "gpu.subgroup_mma_constant_matrix"(%18) : (f16) -> !gpu.mma_matrix<16x16xf16, "COp">
      %20 = "arith.constant"() <{value = 0 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%19, %arg14, %20, %20) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_constant_op"} : () -> ()
    "gpu.func"() <{function_type = (!gpu.mma_matrix<16x16xf32, "AOp">, memref<16x16xf32, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg12: !gpu.mma_matrix<16x16xf32, "AOp">, %arg13: memref<16x16xf32, #spirv.storage_class<StorageBuffer>>):
      %16 = "arith.constant"() <{value = 0 : index}> : () -> index
      %17 = "gpu.subgroup_mma_extract_thread_local"(%arg12, %16) : (!gpu.mma_matrix<16x16xf32, "AOp">, index) -> f32
      "memref.store"(%17, %arg13, %16, %16) : (f32, memref<16x16xf32, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_extract_thread_local_op"} : () -> ()
    "gpu.func"() <{function_type = (f16, !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg9: f16, %arg10: !gpu.mma_matrix<16x16xf16, "COp">, %arg11: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>):
      %14 = "arith.constant"() <{value = 0 : index}> : () -> index
      %15 = "gpu.subgroup_mma_insert_thread_local"(%arg9, %arg10, %14) : (f16, !gpu.mma_matrix<16x16xf16, "COp">, index) -> !gpu.mma_matrix<16x16xf16, "COp">
      "gpu.subgroup_mma_store_matrix"(%15, %arg11, %14, %14) <{leadDimension = 16 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_insert_thread_local_op"} : () -> ()
    "gpu.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg6: !gpu.mma_matrix<16x16xf16, "COp">, %arg7: !gpu.mma_matrix<16x16xf16, "COp">, %arg8: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>):
      %7 = "gpu.subgroup_mma_elementwise"(%arg6, %arg7) <{opType = #gpu<mma_element_wise addf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %8 = "gpu.subgroup_mma_elementwise"(%7) <{opType = #gpu<mma_element_wise negatef>}> : (!gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %9 = "gpu.subgroup_mma_elementwise"(%8, %arg6) <{opType = #gpu<mma_element_wise divf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %10 = "gpu.subgroup_mma_elementwise"(%9, %arg6) <{opType = #gpu<mma_element_wise mulf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %11 = "gpu.subgroup_mma_elementwise"(%10) <{opType = #gpu<mma_element_wise extf>}> : (!gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf32, "COp">
      %12 = "gpu.subgroup_mma_elementwise"(%11) <{opType = #gpu<mma_element_wise truncf>}> : (!gpu.mma_matrix<16x16xf32, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %13 = "arith.constant"() <{value = 0 : index}> : () -> index
      "gpu.subgroup_mma_store_matrix"(%12, %arg8, %13, %13) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_elementwise_op_default"} : () -> ()
    "gpu.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">, f16, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg3: !gpu.mma_matrix<16x16xf16, "COp">, %arg4: f16, %arg5: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>):
      %3 = "arith.constant"() <{value = 0 : index}> : () -> index
      %4 = "gpu.subgroup_mma_constant_matrix"(%arg4) : (f16) -> !gpu.mma_matrix<16x16xf16, "COp">
      %5 = "gpu.subgroup_mma_elementwise"(%arg3, %4) <{opType = #gpu<mma_element_wise mulf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      "gpu.subgroup_mma_store_matrix"(%5, %arg5, %3, %3) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      %6 = "gpu.subgroup_mma_elementwise"(%4, %5) <{opType = #gpu<mma_element_wise mulf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      "gpu.subgroup_mma_store_matrix"(%6, %arg5, %3, %3) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_elementwise_op_matrix_times_scalar"} : () -> ()
    "gpu.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">, f16, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>) -> (), kernel}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: f16, %arg2: memref<16x16xf16, #spirv.storage_class<StorageBuffer>>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.subgroup_mma_constant_matrix"(%arg1) : (f16) -> !gpu.mma_matrix<16x16xf16, "COp">
      %2 = "gpu.subgroup_mma_elementwise"(%arg0, %1) <{opType = #gpu<mma_element_wise addf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      "gpu.subgroup_mma_store_matrix"(%2, %arg2, %0, %0) <{leadDimension = 32 : index}> : (!gpu.mma_matrix<16x16xf16, "COp">, memref<16x16xf16, #spirv.storage_class<StorageBuffer>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 4, 1]>, sym_name = "gpu_wmma_elementwise_op_matrix_plus_scalar"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.6, [Shader, CooperativeMatrixKHR, Float16, Int8], [SPV_KHR_storage_buffer_storage_class, SPV_KHR_cooperative_matrix]>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_5 {
            input: r#"//
// NOTE: this test requires gpu-sm80
//

module attributes {gpu.container_module} {

  // Kernels that run on the device.

  gpu.module @kernels {

    //
    // An NVidia GPU kernel to compute
    //   C = A x B
    // (or, technically, D = A x B + C)
    // using 2:4 structured sparsity for A.
    //
    // This kernel provides building block for sparse compilation of a larger
    // enveloping matrix multiplication computation on a GPU.
    //
    // Operand A values (2:4 sparse): row major format, logically "16x32xf16"
    //                                but "16x16xf16" after compression
    //
    // Operand A metadata:
    //   - The metadata is logically "16x16xi2". Each 2-bit value indicates
    //     the position of a non-zero value within the respective group of 4 elements.
    //   - However, we represent it as "16x2xi16".
    //   - Each sparse instruction type specifies how the metadata should be distributed
    //     among threads. In this case, within each quad (group of 4 consecutive threads
    //     starting with a thread ID which is a multiple of 4), thread 4i and 4i+1
    //     will require to hold the metadata different metadata. For uniformity below,
    //     we just have all threads load metadata, and the way they determine which metadata
    //     to load is given below.
    //   - Thread map for the 16x32x16 instruction is:
    //                     2i -> col 0
    //                 2i + 1 -> col 1
    //
    // Operand B (dense): column major format.
    //
    // Operand C (accum): assumed zero on entry, used as output.
    //
    gpu.func @mma_sp_sync_f16_16832(
        %argA: memref<16x16xf16>,
        %argA_meta: memref<16x2xi16>,
        %argB: memref<8x32xf16>,
        %argC: memref<16x8xf16>) kernel {
      %f0 = arith.constant 0.0 : f16
      %c4 = arith.constant 4 : index
      %c8 = arith.constant 8 : index

      // Assume we have a linear thread id and the kernel launches 32 threads (1 warp).
      // So CUDA launch would be threadblock = (32, 1, 1), grid = (1, 1, 1)
      %lane_id = gpu.thread_id x
      // Which group of 4 threads do we belong to?
      %quad_id = affine.apply affine_map<()[s0]->(s0 floordiv 4)>()[%lane_id]
      // Are we even group or odd group?
      %pair_id = affine.apply affine_map<()[s0]->(s0 mod 2)>()[%lane_id]

      // Now we have
      // MMA lane=0 quad=0 pair=0
      // MMA lane=1 quad=0 pair=1
      // MMA lane=2 quad=0 pair=0
      // MMA lane=3 quad=0 pair=1
      // MMA lane=4 quad=1 pair=0
      // MMA lane=5 quad=1 pair=1
      // ...
      // MMA lane=30 quad=7 pair=2
      // MMA lane=31 quad=7 pair=1
      //
      // gpu.printf "MMA lane=%lld quad=%lld pair=%lld\n" %lane_id, %quad_id, %pair_id : index, index, index

      //===----------------------------------------------------------------------===//
      // Load the operandA metadata
      // (https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#sparse-mma-metadata-16832-f16bf16)
      //===----------------------------------------------------------------------===//

      // For the 16x2xi16 metadata, all threads that load metadata will load one
      // i16 value from the first 8 rows, and one i16 value from the second 8 rows.
      // The i16 values are then put into a i32 with the value from the first 8 rows
      // going in the lower bits.
      //
      // The below IR loads and combines the two pieces of i16 metadata required.
      // Obviously, it's possible to re-pack the metadata before launching the kernel in
      // order to eliminate this cost and load a single i32 operand. This just shows
      // how to put them together if you do the naive load per the diagram in
      // the PTX docs. Technically only the first two threads in each quad need
      // to do this, but for simplicity we just have all threads participate since
      // it can't hurt.
      //
      // The mapping is
      // Lower i16 bits <- (thread_id) -> load A_meta[ quad_id    , pair_id]
      // Lower i16 bits <- (thread_id) -> load A_meta[ quad_id + 8, pair_id]

      %quad_id_plus_8 = affine.apply affine_map<()[s0]->(s0 + 8)>()[%quad_id]
      %meta_A_per_thread0 = memref.load %argA_meta[%quad_id       , %pair_id] : memref<16x2xi16>
      %meta_A_per_thread1 = memref.load %argA_meta[%quad_id_plus_8, %pair_id] : memref<16x2xi16>

      %low_i32  = arith.extui %meta_A_per_thread0 : i16 to i32
      %high_i32 = arith.extui %meta_A_per_thread1 : i16 to i32

      %meta_init = arith.constant dense<0> : vector<2xi16>
      %meta_low  = vector.insert %meta_A_per_thread0, %meta_init[0] : i16 into vector<2xi16>
      %meta      = vector.insert %meta_A_per_thread1, %meta_low[1]  : i16 into vector<2xi16>

      //===----------------------------------------------------------------------===//
      // Load operandA
      //===----------------------------------------------------------------------===//

      // Load the actual fragments for the sparse values. This can be done using ldmatrix,
      // but here we just do naive individual loads, which would also be required for
      // a layout/element type that is not compatible with ldmatrix (e.g. i8 transpose load).
      //
      // The thread map here is different that operandA metadata. Each thread will
      // load one 2xf16 vector from each of the four (8x8xf16) quadrants fo the 16x16xf16
      // operand.
      //
      // The (thread_id)->(row, col) map within each 8x4x(2xf16) quadrant is (t)->(t/4, t%4). We
      // can use "affine.delinearize_index" which means the same thing.

      %quad_row, %col_8x4 = affine.delinearize_index %lane_id into (%c8, %c4) : index, index
      %quad_col = affine.apply affine_map<()[s0]->(s0 * 2)>()[%col_8x4] // account for 2xf16/col

      // Load quad (0, 0)
      %A_quad00 = vector.transfer_read %argA[%quad_row, %quad_col], %f0 {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>

      // Load quad (1, 0). Just shift row down 8.
      %quad_row_plus_8 = affine.apply affine_map<(d0)[]->(d0+8)>(%quad_row)[]
      %A_quad10 = vector.transfer_read %argA[%quad_row_plus_8, %quad_col], %f0 {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>

      // Load quad (0, 1). Just shift col right 8 (4 2xf16 values)
      %quad_col_plus_8 = affine.apply affine_map<(d0)[]->(d0+8)>(%quad_col)[]
      %A_quad01 = vector.transfer_read %argA[%quad_row, %quad_col_plus_8], %f0 {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>

      // Load quad (1, 1)
      %A_quad11 = vector.transfer_read %argA[%quad_row_plus_8, %quad_col_plus_8], %f0 {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>

      // Assemble the elements into a vector
      %A_init0 = arith.constant dense<0.0> : vector<4x2xf16>
      %A_data0 = vector.insert %A_quad00, %A_init0[0] : vector<2xf16> into vector<4x2xf16>
      %A_data1 = vector.insert %A_quad10, %A_data0[1] : vector<2xf16> into vector<4x2xf16>
      %A_data2 = vector.insert %A_quad01, %A_data1[2] : vector<2xf16> into vector<4x2xf16>
      %A_data  = vector.insert %A_quad11, %A_data2[3] : vector<2xf16> into vector<4x2xf16>

      //===----------------------------------------------------------------------===//
      // Load operand B
      //===----------------------------------------------------------------------===//

      // Load the actual fragments for the dense values. This can be done using ldmatrix,
      // but here we just do naive individual loads, as would be required if we could
      // not use ldmatrix.
      //
      // The thread map here is different from operandA. This operand is in the form
      // memref<8x32xf16> (col major). Each thread load a 2xf16 vector from a
      // 8x8xf16 quadrant.
      //
      // The (thread_id)->(col, row) map within each 8x4x(2xf16) quadrant is
      // (t) -> (t/4, t % 4). So we can re-use some of the calculation from A.

      // Load quad (0, 0)
      %B_quad0 = vector.transfer_read %argB[%quad_row, %quad_col],  %f0 {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>

      // Load quad (0, 1)
      %B_quad1 = vector.transfer_read %argB[%quad_row, %quad_col_plus_8],  %f0 {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>

      // Load quad (0, 2)
      %quad_col_plus_16 = affine.apply affine_map<()[s0]->(s0 + 16)>()[%quad_col]
      %B_quad2 = vector.transfer_read %argB[%quad_row, %quad_col_plus_16], %f0 {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>

      // Load quad (0, 3)
      %quad_col_plus_24 = affine.apply affine_map<()[s0]->(s0 + 24)>()[%quad_col]
      %B_quad3 = vector.transfer_read %argB[%quad_row, %quad_col_plus_24], %f0 {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>

      // Assemble into vector
      %B_init0 = arith.constant dense<0.0> : vector<4x2xf16>
      %B_data0 = vector.insert %B_quad0, %B_init0[0] : vector<2xf16> into vector<4x2xf16>
      %B_data1 = vector.insert %B_quad1, %B_data0[1] : vector<2xf16> into vector<4x2xf16>
      %B_data2 = vector.insert %B_quad2, %B_data1[2] : vector<2xf16> into vector<4x2xf16>
      %B_data  = vector.insert %B_quad3, %B_data2[3] : vector<2xf16> into vector<4x2xf16>

      // For now just say accum is a zero-d register
      %accum = arith.constant dense<0.0> : vector<2x2xf16>

      gpu.barrier

      // Sparsity selector. For 16x8x32, the default "0" means threads T0/T1
      // within each group of four threads contribute metadata.
      %d = nvgpu.mma.sp.sync(%A_data, %B_data, %accum)
           metadata(%meta)
           {mmaShape = [16, 8, 32]} : (vector<4x2xf16>, vector<4x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>

      //===----------------------------------------------------------------------===//
      // Write back results to gpu global memory
      //===----------------------------------------------------------------------===//

      // The mma instruction gave us two 2xf16 vectors per thread. These values
      // correspond to different positions in the 16x8xf16 result matrix. Each value belongs
      // to one of the 8x4x(2xf16) halves. The halves are indexed as follows (as you might guess):
      // vector0: (tid) -> (tid / 4    ,  tid %4)
      // vector1: (tid) -> (tid / 4 + 8,  tid %4)
      %C_0 = vector.extract %d[0] : vector<2xf16> from vector<2x2xf16>
      %C_1 = vector.extract %d[1] : vector<2xf16> from vector<2x2xf16>
      vector.transfer_write %C_0, %argC[%quad_row,        %quad_col] {in_bounds = [true]} : vector<2xf16>, memref<16x8xf16>
      vector.transfer_write %C_1, %argC[%quad_row_plus_8, %quad_col] {in_bounds = [true]} : vector<2xf16>, memref<16x8xf16>

      gpu.return
    }
  }

  // Code than runs on the host.

  //
  // This test performs a matrix multiplication
  //   C = A x B
  // using NVidia 2:4 structured sparsity for A.
  //
  func.func @main() {
    %f0  = arith.constant 0.0 : f16
    %c0  = arith.constant 0   : index
    %c1  = arith.constant 1   : index
    %c2  = arith.constant 2   : index
    %c8  = arith.constant 8   : index
    %c16 = arith.constant 16  : index
    %c32 = arith.constant 32  : index
    %c64 = arith.constant 64  : index

    // Matrices A, B, C (16x32, 32x8, 16x8).
    %a = memref.alloc() : memref<16x16xf16>  // 16x32 but 2:4, row-major
    %b = memref.alloc() : memref<8x32xf16>   // regular dense  column-major
    %c = memref.alloc() : memref<16x8xf16>   // accumulator    row-major

    // Metadata for A.
    %m = memref.alloc() : memref<16x2xi16>

    //
    // Setup matrix A.
    //
    scf.for %ai = %c0 to %c16 step %c1 {
      scf.for %aj = %c0 to %c16 step %c1 {
        %a0 = arith.addi %ai, %aj : index
        %a1 = arith.addi %a0, %c1 : index
        %a2 = arith.index_cast %a1 : index to i32
        %a3 = arith.sitofp %a2 : i32 to f16
        memref.store %a3, %a[%ai, %aj] : memref<16x16xf16>
      }
    }

    //
    // Setup metadata for matrix A.
    //
    // Here we assume that all 2:4 elements are in pos 0 and 2,
    // viz. in matrix
    //   | A 0 B 0 |
    //   { 0   2   }
    //
    // Note that within each i16, we need little-endian
    // storage of the indices, as follows:
    //
    //   10 00 10 00 10 00 10 00 10 00 10 00 = 0x8888
    //
    %bits = arith.constant 0x8888 : i16
    scf.for %mi = %c0 to %c16 step %c1 {
      memref.store %bits, %m[%mi, %c0] : memref<16x2xi16>
      memref.store %bits, %m[%mi, %c1] : memref<16x2xi16>
    }

    //
    // Setup matrix B.
    //
    scf.for %bi = %c0 to %c8 step %c1 {
      scf.for %bj = %c0 to %c32 step %c1 {
        %b0 = arith.subi %bi, %bj : index
        %b1 = arith.index_cast %b0 : index to i32
        %b2 = arith.sitofp %b1 : i32 to f16
        memref.store %b2, %b[%bi, %bj] : memref<8x32xf16>
      }
    }

    //
    // Reset matrix C.
    //
    scf.for %ci = %c0 to %c16 step %c1 {
      scf.for %cj = %c0 to %c8 step %c1 {
        memref.store %f0, %c[%ci, %cj] : memref<16x8xf16>
      }
    }

    //
    // Sanity check on **compressed** input matrix A.
    //
    // Note that it really is a 16x32 matrix:
    //   | 1 0 2 0 3 0 ...
    //   | 2 0 3 0 4 0 ...
    //   etc.
    //
    //
    scf.for %pai = %c0 to %c16 step %c1 {
      %pa0 = vector.transfer_read %a[%pai, %c0], %f0 : memref<16x16xf16>, vector<16xf16>
      vector.print %pa0 : vector<16xf16>
    }

    //
    // Sanity check on input matrix 32x8 B.
    // Note that this is really shown as B^T
    //
    //
    //
    scf.for %pbi = %c0 to %c8 step %c1 {
      %pb0 = vector.transfer_read %b[%pbi, %c0], %f0 : memref<8x32xf16>, vector<32xf16>
      vector.print %pb0 : vector<32xf16>
    }

    // Maps the provided host buffers into the device address space.
    // Writes from the host are guaranteed to be visible to device
    // kernels that are launched afterwards. Writes from the device
    // are guaranteed to be visible on the host after synchronizing
    // with the device kernel completion.
    %cast_a = memref.cast %a : memref<16x16xf16> to memref<*xf16>
    gpu.host_register %cast_a : memref<*xf16>
    %cast_m = memref.cast %m : memref<16x2xi16> to memref<*xi16>
    gpu.host_register %cast_m : memref<*xi16>
    %cast_b = memref.cast %b : memref<8x32xf16> to memref<*xf16>
    gpu.host_register %cast_b : memref<*xf16>
    %cast_c = memref.cast %c : memref<16x8xf16> to memref<*xf16>
    gpu.host_register %cast_c : memref<*xf16>

    // Call the kernel, using a single warp of 32 threads.
    %t1  = arith.constant 1  : index
    %t32 = arith.constant 32 : index
    gpu.launch_func
            @kernels::@mma_sp_sync_f16_16832
            blocks  in (%t1,  %t1, %t1) // gridSizeX,Y,Z
            threads in (%t32, %t1, %t1) // blockSizeX,Y,Z
            args(%a : memref<16x16xf16>,
                 %m : memref<16x2xi16>,
                 %b : memref<8x32xf16>,
                 %c : memref<16x8xf16>)

    // Unmaps the host buffers.
    gpu.host_unregister %cast_a : memref<*xf16>
    gpu.host_unregister %cast_m : memref<*xi16>
    gpu.host_unregister %cast_b : memref<*xf16>
    gpu.host_unregister %cast_c : memref<*xf16>

    //
    // Verify computed matrix C.
    //
    //
    scf.for %pci = %c0 to %c16 step %c1 {
      %pc0 = vector.transfer_read %c[%pci, %c0], %f0 : memref<16x8xf16>, vector<8xf16>
      vector.print %pc0 : vector<8xf16>
    }

    return
  }
}
"#,
            custom: r#"#map = affine_map<()[s0] -> (s0 floordiv 4)>
#map1 = affine_map<()[s0] -> (s0 mod 2)>
#map2 = affine_map<()[s0] -> (s0 + 8)>
#map3 = affine_map<()[s0] -> (s0 * 2)>
#map4 = affine_map<(d0) -> (d0 + 8)>
#map5 = affine_map<()[s0] -> (s0 + 16)>
#map6 = affine_map<()[s0] -> (s0 + 24)>
module attributes {gpu.container_module} {
  gpu.module @kernels {
    gpu.func @mma_sp_sync_f16_16832(%arg0: memref<16x16xf16>, %arg1: memref<16x2xi16>, %arg2: memref<8x32xf16>, %arg3: memref<16x8xf16>) kernel {
      %cst = arith.constant 0.000000e+00 : f16
      %c4 = arith.constant 4 : index
      %c8 = arith.constant 8 : index
      %thread_id_x = gpu.thread_id x
      %0 = affine.apply #map()[%thread_id_x]
      %1 = affine.apply #map1()[%thread_id_x]
      %2 = affine.apply #map2()[%0]
      %3 = memref.load %arg1[%0, %1] : memref<16x2xi16>
      %4 = memref.load %arg1[%2, %1] : memref<16x2xi16>
      %5 = arith.extui %3 : i16 to i32
      %6 = arith.extui %4 : i16 to i32
      %cst_0 = arith.constant dense<0> : vector<2xi16>
      %7 = vector.insert %3, %cst_0 [0] : i16 into vector<2xi16>
      %8 = vector.insert %4, %7 [1] : i16 into vector<2xi16>
      %9:2 = affine.delinearize_index %thread_id_x into (%c8, %c4) : index, index
      %10 = affine.apply #map3()[%9#1]
      %11 = vector.transfer_read %arg0[%9#0, %10], %cst {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>
      %12 = affine.apply #map4(%9#0)
      %13 = vector.transfer_read %arg0[%12, %10], %cst {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>
      %14 = affine.apply #map4(%10)
      %15 = vector.transfer_read %arg0[%9#0, %14], %cst {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>
      %16 = vector.transfer_read %arg0[%12, %14], %cst {in_bounds = [true]} : memref<16x16xf16>, vector<2xf16>
      %cst_1 = arith.constant dense<0.000000e+00> : vector<4x2xf16>
      %17 = vector.insert %11, %cst_1 [0] : vector<2xf16> into vector<4x2xf16>
      %18 = vector.insert %13, %17 [1] : vector<2xf16> into vector<4x2xf16>
      %19 = vector.insert %15, %18 [2] : vector<2xf16> into vector<4x2xf16>
      %20 = vector.insert %16, %19 [3] : vector<2xf16> into vector<4x2xf16>
      %21 = vector.transfer_read %arg2[%9#0, %10], %cst {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>
      %22 = vector.transfer_read %arg2[%9#0, %14], %cst {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>
      %23 = affine.apply #map5()[%10]
      %24 = vector.transfer_read %arg2[%9#0, %23], %cst {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>
      %25 = affine.apply #map6()[%10]
      %26 = vector.transfer_read %arg2[%9#0, %25], %cst {in_bounds = [true]} : memref<8x32xf16>, vector<2xf16>
      %cst_2 = arith.constant dense<0.000000e+00> : vector<4x2xf16>
      %27 = vector.insert %21, %cst_2 [0] : vector<2xf16> into vector<4x2xf16>
      %28 = vector.insert %22, %27 [1] : vector<2xf16> into vector<4x2xf16>
      %29 = vector.insert %24, %28 [2] : vector<2xf16> into vector<4x2xf16>
      %30 = vector.insert %26, %29 [3] : vector<2xf16> into vector<4x2xf16>
      %cst_3 = arith.constant dense<0.000000e+00> : vector<2x2xf16>
      gpu.barrier
      %31 = nvgpu.mma.sp.sync(%20, %30, %cst_3) metadata(%8) {mmaShape = [16, 8, 32]} : (vector<4x2xf16>, vector<4x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
      %32 = vector.extract %31[0] : vector<2xf16> from vector<2x2xf16>
      %33 = vector.extract %31[1] : vector<2xf16> from vector<2x2xf16>
      vector.transfer_write %32, %arg3[%9#0, %10] {in_bounds = [true]} : vector<2xf16>, memref<16x8xf16>
      vector.transfer_write %33, %arg3[%12, %10] {in_bounds = [true]} : vector<2xf16>, memref<16x8xf16>
      gpu.return
    }
  }
  func.func @main() {
    %cst = arith.constant 0.000000e+00 : f16
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c32 = arith.constant 32 : index
    %c64 = arith.constant 64 : index
    %alloc = memref.alloc() : memref<16x16xf16>
    %alloc_0 = memref.alloc() : memref<8x32xf16>
    %alloc_1 = memref.alloc() : memref<16x8xf16>
    %alloc_2 = memref.alloc() : memref<16x2xi16>
    scf.for %arg0 = %c0 to %c16 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        %0 = arith.addi %arg0, %arg1 : index
        %1 = arith.addi %0, %c1 : index
        %2 = arith.index_cast %1 : index to i32
        %3 = arith.sitofp %2 : i32 to f16
        memref.store %3, %alloc[%arg0, %arg1] : memref<16x16xf16>
      }
    }
    %c-30584_i16 = arith.constant -30584 : i16
    scf.for %arg0 = %c0 to %c16 step %c1 {
      memref.store %c-30584_i16, %alloc_2[%arg0, %c0] : memref<16x2xi16>
      memref.store %c-30584_i16, %alloc_2[%arg0, %c1] : memref<16x2xi16>
    }
    scf.for %arg0 = %c0 to %c8 step %c1 {
      scf.for %arg1 = %c0 to %c32 step %c1 {
        %0 = arith.subi %arg0, %arg1 : index
        %1 = arith.index_cast %0 : index to i32
        %2 = arith.sitofp %1 : i32 to f16
        memref.store %2, %alloc_0[%arg0, %arg1] : memref<8x32xf16>
      }
    }
    scf.for %arg0 = %c0 to %c16 step %c1 {
      scf.for %arg1 = %c0 to %c8 step %c1 {
        memref.store %cst, %alloc_1[%arg0, %arg1] : memref<16x8xf16>
      }
    }
    scf.for %arg0 = %c0 to %c16 step %c1 {
      %0 = vector.transfer_read %alloc[%arg0, %c0], %cst : memref<16x16xf16>, vector<16xf16>
      vector.print %0 : vector<16xf16>
    }
    scf.for %arg0 = %c0 to %c8 step %c1 {
      %0 = vector.transfer_read %alloc_0[%arg0, %c0], %cst : memref<8x32xf16>, vector<32xf16>
      vector.print %0 : vector<32xf16>
    }
    %cast = memref.cast %alloc : memref<16x16xf16> to memref<*xf16>
    gpu.host_register %cast : memref<*xf16>
    %cast_3 = memref.cast %alloc_2 : memref<16x2xi16> to memref<*xi16>
    gpu.host_register %cast_3 : memref<*xi16>
    %cast_4 = memref.cast %alloc_0 : memref<8x32xf16> to memref<*xf16>
    gpu.host_register %cast_4 : memref<*xf16>
    %cast_5 = memref.cast %alloc_1 : memref<16x8xf16> to memref<*xf16>
    gpu.host_register %cast_5 : memref<*xf16>
    %c1_6 = arith.constant 1 : index
    %c32_7 = arith.constant 32 : index
    gpu.launch_func  @kernels::@mma_sp_sync_f16_16832 blocks in (%c1_6, %c1_6, %c1_6) threads in (%c32_7, %c1_6, %c1_6)  args(%alloc : memref<16x16xf16>, %alloc_2 : memref<16x2xi16>, %alloc_0 : memref<8x32xf16>, %alloc_1 : memref<16x8xf16>)
    gpu.host_unregister %cast : memref<*xf16>
    gpu.host_unregister %cast_3 : memref<*xi16>
    gpu.host_unregister %cast_4 : memref<*xf16>
    gpu.host_unregister %cast_5 : memref<*xf16>
    scf.for %arg0 = %c0 to %c16 step %c1 {
      %0 = vector.transfer_read %alloc_1[%arg0, %c0], %cst : memref<16x8xf16>, vector<8xf16>
      vector.print %0 : vector<8xf16>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<()[s0] -> (s0 floordiv 4)>
#map1 = affine_map<()[s0] -> (s0 mod 2)>
#map2 = affine_map<()[s0] -> (s0 + 8)>
#map3 = affine_map<()[s0] -> (s0 * 2)>
#map4 = affine_map<(d0, d1) -> (d1)>
#map5 = affine_map<(d0) -> (d0 + 8)>
#map6 = affine_map<()[s0] -> (s0 + 16)>
#map7 = affine_map<()[s0] -> (s0 + 24)>
"builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (memref<16x16xf16>, memref<16x2xi16>, memref<8x32xf16>, memref<16x8xf16>) -> (), kernel}> ({
    ^bb0(%arg10: memref<16x16xf16>, %arg11: memref<16x2xi16>, %arg12: memref<8x32xf16>, %arg13: memref<16x8xf16>):
      %29 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
      %30 = "arith.constant"() <{value = 4 : index}> : () -> index
      %31 = "arith.constant"() <{value = 8 : index}> : () -> index
      %32 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %33 = "affine.apply"(%32) <{map = #map}> : (index) -> index
      %34 = "affine.apply"(%32) <{map = #map1}> : (index) -> index
      %35 = "affine.apply"(%33) <{map = #map2}> : (index) -> index
      %36 = "memref.load"(%arg11, %33, %34) : (memref<16x2xi16>, index, index) -> i16
      %37 = "memref.load"(%arg11, %35, %34) : (memref<16x2xi16>, index, index) -> i16
      %38 = "arith.extui"(%36) : (i16) -> i32
      %39 = "arith.extui"(%37) : (i16) -> i32
      %40 = "arith.constant"() <{value = dense<0> : vector<2xi16>}> : () -> vector<2xi16>
      %41 = "vector.insert"(%36, %40) <{static_position = array<i64: 0>}> : (i16, vector<2xi16>) -> vector<2xi16>
      %42 = "vector.insert"(%37, %41) <{static_position = array<i64: 1>}> : (i16, vector<2xi16>) -> vector<2xi16>
      %43:2 = "affine.delinearize_index"(%32, %31, %30) <{static_basis = array<i64: -9223372036854775808, -9223372036854775808>}> : (index, index, index) -> (index, index)
      %44 = "affine.apply"(%43#1) <{map = #map3}> : (index) -> index
      %45 = "vector.transfer_read"(%arg10, %43#0, %44, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<16x16xf16>, index, index, f16) -> vector<2xf16>
      %46 = "affine.apply"(%43#0) <{map = #map5}> : (index) -> index
      %47 = "vector.transfer_read"(%arg10, %46, %44, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<16x16xf16>, index, index, f16) -> vector<2xf16>
      %48 = "affine.apply"(%44) <{map = #map5}> : (index) -> index
      %49 = "vector.transfer_read"(%arg10, %43#0, %48, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<16x16xf16>, index, index, f16) -> vector<2xf16>
      %50 = "vector.transfer_read"(%arg10, %46, %48, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<16x16xf16>, index, index, f16) -> vector<2xf16>
      %51 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4x2xf16>}> : () -> vector<4x2xf16>
      %52 = "vector.insert"(%45, %51) <{static_position = array<i64: 0>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %53 = "vector.insert"(%47, %52) <{static_position = array<i64: 1>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %54 = "vector.insert"(%49, %53) <{static_position = array<i64: 2>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %55 = "vector.insert"(%50, %54) <{static_position = array<i64: 3>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %56 = "vector.transfer_read"(%arg12, %43#0, %44, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<8x32xf16>, index, index, f16) -> vector<2xf16>
      %57 = "vector.transfer_read"(%arg12, %43#0, %48, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<8x32xf16>, index, index, f16) -> vector<2xf16>
      %58 = "affine.apply"(%44) <{map = #map6}> : (index) -> index
      %59 = "vector.transfer_read"(%arg12, %43#0, %58, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<8x32xf16>, index, index, f16) -> vector<2xf16>
      %60 = "affine.apply"(%44) <{map = #map7}> : (index) -> index
      %61 = "vector.transfer_read"(%arg12, %43#0, %60, %29) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<8x32xf16>, index, index, f16) -> vector<2xf16>
      %62 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4x2xf16>}> : () -> vector<4x2xf16>
      %63 = "vector.insert"(%56, %62) <{static_position = array<i64: 0>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %64 = "vector.insert"(%57, %63) <{static_position = array<i64: 1>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %65 = "vector.insert"(%59, %64) <{static_position = array<i64: 2>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %66 = "vector.insert"(%61, %65) <{static_position = array<i64: 3>}> : (vector<2xf16>, vector<4x2xf16>) -> vector<4x2xf16>
      %67 = "arith.constant"() <{value = dense<0.000000e+00> : vector<2x2xf16>}> : () -> vector<2x2xf16>
      "gpu.barrier"() <{scope = #gpu.barrier_scope<workgroup>}> : () -> ()
      %68 = "nvgpu.mma.sp.sync"(%55, %66, %67, %42) <{mmaShape = [16, 8, 32], sparsitySelector = 0 : i32}> : (vector<4x2xf16>, vector<4x2xf16>, vector<2x2xf16>, vector<2xi16>) -> vector<2x2xf16>
      %69 = "vector.extract"(%68) <{static_position = array<i64: 0>}> : (vector<2x2xf16>) -> vector<2xf16>
      %70 = "vector.extract"(%68) <{static_position = array<i64: 1>}> : (vector<2x2xf16>) -> vector<2xf16>
      "vector.transfer_write"(%69, %arg13, %43#0, %44) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map4}> : (vector<2xf16>, memref<16x8xf16>, index, index) -> ()
      "vector.transfer_write"(%70, %arg13, %46, %44) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map4}> : (vector<2xf16>, memref<16x8xf16>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "mma_sp_sync_f16_16832"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 2 : index}> : () -> index
    %4 = "arith.constant"() <{value = 8 : index}> : () -> index
    %5 = "arith.constant"() <{value = 16 : index}> : () -> index
    %6 = "arith.constant"() <{value = 32 : index}> : () -> index
    %7 = "arith.constant"() <{value = 64 : index}> : () -> index
    %8 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    %9 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x32xf16>
    %10 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x8xf16>
    %11 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x2xi16>
    "scf.for"(%1, %5, %2) ({
    ^bb0(%arg8: index):
      "scf.for"(%1, %5, %2) ({
      ^bb0(%arg9: index):
        %25 = "arith.addi"(%arg8, %arg9) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %26 = "arith.addi"(%25, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %27 = "arith.index_cast"(%26) : (index) -> i32
        %28 = "arith.sitofp"(%27) : (i32) -> f16
        "memref.store"(%28, %8, %arg8, %arg9) : (f16, memref<16x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %12 = "arith.constant"() <{value = -30584 : i16}> : () -> i16
    "scf.for"(%1, %5, %2) ({
    ^bb0(%arg7: index):
      "memref.store"(%12, %11, %arg7, %1) : (i16, memref<16x2xi16>, index, index) -> ()
      "memref.store"(%12, %11, %arg7, %2) : (i16, memref<16x2xi16>, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%1, %4, %2) ({
    ^bb0(%arg5: index):
      "scf.for"(%1, %6, %2) ({
      ^bb0(%arg6: index):
        %22 = "arith.subi"(%arg5, %arg6) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %23 = "arith.index_cast"(%22) : (index) -> i32
        %24 = "arith.sitofp"(%23) : (i32) -> f16
        "memref.store"(%24, %9, %arg5, %arg6) : (f16, memref<8x32xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%1, %5, %2) ({
    ^bb0(%arg3: index):
      "scf.for"(%1, %4, %2) ({
      ^bb0(%arg4: index):
        "memref.store"(%0, %10, %arg3, %arg4) : (f16, memref<16x8xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%1, %5, %2) ({
    ^bb0(%arg2: index):
      %21 = "vector.transfer_read"(%8, %arg2, %1, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<16x16xf16>, index, index, f16) -> vector<16xf16>
      "vector.print"(%21) <{punctuation = #vector.punctuation<newline>}> : (vector<16xf16>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%1, %4, %2) ({
    ^bb0(%arg1: index):
      %20 = "vector.transfer_read"(%9, %arg1, %1, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<8x32xf16>, index, index, f16) -> vector<32xf16>
      "vector.print"(%20) <{punctuation = #vector.punctuation<newline>}> : (vector<32xf16>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %13 = "memref.cast"(%8) : (memref<16x16xf16>) -> memref<*xf16>
    "gpu.host_register"(%13) : (memref<*xf16>) -> ()
    %14 = "memref.cast"(%11) : (memref<16x2xi16>) -> memref<*xi16>
    "gpu.host_register"(%14) : (memref<*xi16>) -> ()
    %15 = "memref.cast"(%9) : (memref<8x32xf16>) -> memref<*xf16>
    "gpu.host_register"(%15) : (memref<*xf16>) -> ()
    %16 = "memref.cast"(%10) : (memref<16x8xf16>) -> memref<*xf16>
    "gpu.host_register"(%16) : (memref<*xf16>) -> ()
    %17 = "arith.constant"() <{value = 1 : index}> : () -> index
    %18 = "arith.constant"() <{value = 32 : index}> : () -> index
    "gpu.launch_func"(%17, %17, %17, %18, %17, %17, %8, %11, %9, %10) <{kernel = @kernels::@mma_sp_sync_f16_16832, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 4, 0>}> : (index, index, index, index, index, index, memref<16x16xf16>, memref<16x2xi16>, memref<8x32xf16>, memref<16x8xf16>) -> ()
    "gpu.host_unregister"(%13) : (memref<*xf16>) -> ()
    "gpu.host_unregister"(%14) : (memref<*xi16>) -> ()
    "gpu.host_unregister"(%15) : (memref<*xf16>) -> ()
    "gpu.host_unregister"(%16) : (memref<*xf16>) -> ()
    "scf.for"(%1, %5, %2) ({
    ^bb0(%arg0: index):
      %19 = "vector.transfer_read"(%10, %arg0, %1, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map4}> : (memref<16x8xf16>, index, index, f16) -> vector<8xf16>
      "vector.print"(%19) <{punctuation = #vector.punctuation<newline>}> : (vector<8xf16>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept gpu_dialect_cover_6 {
            input: r#"gpu.module @test_module_0 {
  func.func @gpu_index_ops()
      -> (index, index, index, index, index, index,
          index, index, index, index, index, index,
          index) {
    %tIdX = gpu.thread_id x
    %tIdY = gpu.thread_id y
    %tIdZ = gpu.thread_id z

    %bDimX = gpu.block_dim x
    %bDimY = gpu.block_dim y
    %bDimZ = gpu.block_dim z

    %bIdX = gpu.block_id x
    %bIdY = gpu.block_id y
    %bIdZ = gpu.block_id z

    %gDimX = gpu.grid_dim x
    %gDimY = gpu.grid_dim y
    %gDimZ = gpu.grid_dim z

    %laneId = gpu.lane_id

    func.return %tIdX, %tIdY, %tIdZ, %bDimX, %bDimY, %bDimZ,
               %bIdX, %bIdY, %bIdZ, %gDimX, %gDimY, %gDimZ,
               %laneId
        : index, index, index, index, index, index,
          index, index, index, index, index, index,
          index
  }
}



gpu.module @test_module_1 {
  func.func @gpu_index_comp(%idx : index) -> index {
    %0 = arith.addi %idx, %idx : index
    func.return %0 : index
  }
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%toplevel_module: !transform.any_op {transform.readonly}) {
    %gpu_module = transform.structured.match ops{["gpu.module"]} in %toplevel_module
      : (!transform.any_op) -> !transform.any_op
    transform.apply_conversion_patterns to %gpu_module {
      transform.apply_conversion_patterns.dialect_to_llvm "arith"
      transform.apply_conversion_patterns.dialect_to_llvm "cf"
      transform.apply_conversion_patterns.vector.vector_to_llvm
      transform.apply_conversion_patterns.func.func_to_llvm
      transform.apply_conversion_patterns.dialect_to_llvm "memref"
      transform.apply_conversion_patterns.gpu.gpu_to_nvvm {benefit = 10 : i16}
      transform.apply_conversion_patterns.gpu.gpu_wmma_to_nvvm
      transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm {has_redux = true}
      transform.apply_conversion_patterns.nvgpu.nvgpu_to_nvvm
    } with type_converter {
      transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter
        {index_bitwidth = 32, use_opaque_pointers = true}
    } {
      legal_dialects = ["llvm", "memref", "nvvm"],
      legal_ops = ["gpu.module", "gpu.yield"],
      illegal_dialects = ["gpu"],
      illegal_ops = ["llvm.cos", "llvm.exp", "llvm.exp2", "llvm.fabs", "llvm.fceil",
                    "llvm.ffloor", "llvm.log", "llvm.log10", "llvm.log2", "llvm.pow",
                    "llvm.sin", "llvm.sqrt"],
      partial_conversion
    } : !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module_0 {
    func.func @gpu_index_ops() -> (index, index, index, index, index, index, index, index, index, index, index, index, index) {
      %thread_id_x = gpu.thread_id x
      %thread_id_y = gpu.thread_id y
      %thread_id_z = gpu.thread_id z
      %block_dim_x = gpu.block_dim x
      %block_dim_y = gpu.block_dim y
      %block_dim_z = gpu.block_dim z
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %block_id_z = gpu.block_id z
      %grid_dim_x = gpu.grid_dim x
      %grid_dim_y = gpu.grid_dim y
      %grid_dim_z = gpu.grid_dim z
      %0 = gpu.lane_id
      return %thread_id_x, %thread_id_y, %thread_id_z, %block_dim_x, %block_dim_y, %block_dim_z, %block_id_x, %block_id_y, %block_id_z, %grid_dim_x, %grid_dim_y, %grid_dim_z, %0 : index, index, index, index, index, index, index, index, index, index, index, index, index
    }
  }
  gpu.module @test_module_1 {
    func.func @gpu_index_comp(%arg0: index) -> index {
      %0 = arith.addi %arg0, %arg0 : index
      return %0 : index
    }
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["gpu.module"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      transform.apply_conversion_patterns to %0 {
        transform.apply_conversion_patterns.dialect_to_llvm "arith"
        transform.apply_conversion_patterns.dialect_to_llvm "cf"
        transform.apply_conversion_patterns.vector.vector_to_llvm
        transform.apply_conversion_patterns.func.func_to_llvm
        transform.apply_conversion_patterns.dialect_to_llvm "memref"
        transform.apply_conversion_patterns.gpu.gpu_to_nvvm {benefit = 10 : i16}
        transform.apply_conversion_patterns.gpu.gpu_wmma_to_nvvm
        transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm {has_redux = true}
        transform.apply_conversion_patterns.nvgpu.nvgpu_to_nvvm
      } with type_converter {
        transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter {index_bitwidth = 32 : i64, use_opaque_pointers = true}
      } {illegal_dialects = ["gpu"], illegal_ops = ["llvm.cos", "llvm.exp", "llvm.exp2", "llvm.fabs", "llvm.fceil", "llvm.ffloor", "llvm.log", "llvm.log10", "llvm.log2", "llvm.pow", "llvm.sin", "llvm.sqrt"], legal_dialects = ["llvm", "memref", "nvvm"], legal_ops = ["gpu.module", "gpu.yield"], partial_conversion} : !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_0"}> ({
    "func.func"() <{function_type = () -> (index, index, index, index, index, index, index, index, index, index, index, index, index), sym_name = "gpu_index_ops"}> ({
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %3 = "gpu.thread_id"() <{dimension = #gpu<dim y>}> : () -> index
      %4 = "gpu.thread_id"() <{dimension = #gpu<dim z>}> : () -> index
      %5 = "gpu.block_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %6 = "gpu.block_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %7 = "gpu.block_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %8 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %9 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %10 = "gpu.block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %11 = "gpu.grid_dim"() <{dimension = #gpu<dim x>}> : () -> index
      %12 = "gpu.grid_dim"() <{dimension = #gpu<dim y>}> : () -> index
      %13 = "gpu.grid_dim"() <{dimension = #gpu<dim z>}> : () -> index
      %14 = "gpu.lane_id"() : () -> index
      "func.return"(%2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12, %13, %14) : (index, index, index, index, index, index, index, index, index, index, index, index, index) -> ()
    }) : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "test_module_1"}> ({
    "func.func"() <{function_type = (index) -> index, sym_name = "gpu_index_comp"}> ({
    ^bb0(%arg1: index):
      %1 = "arith.addi"(%arg1, %arg1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "func.return"(%1) : (index) -> ()
    }) : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["gpu.module"]}> : (!transform.any_op) -> !transform.any_op
      "transform.apply_conversion_patterns"(%0) <{illegal_dialects = ["gpu"], illegal_ops = ["llvm.cos", "llvm.exp", "llvm.exp2", "llvm.fabs", "llvm.fceil", "llvm.ffloor", "llvm.log", "llvm.log10", "llvm.log2", "llvm.pow", "llvm.sin", "llvm.sqrt"], legal_dialects = ["llvm", "memref", "nvvm"], legal_ops = ["gpu.module", "gpu.yield"], partial_conversion}> ({
        "transform.apply_conversion_patterns.dialect_to_llvm"() <{dialect_name = "arith"}> : () -> ()
        "transform.apply_conversion_patterns.dialect_to_llvm"() <{dialect_name = "cf"}> : () -> ()
        "transform.apply_conversion_patterns.vector.vector_to_llvm"() <{force_32bit_vector_indices = true, reassociate_fp_reductions = false, use_vector_alignment = false}> : () -> ()
        "transform.apply_conversion_patterns.func.func_to_llvm"() : () -> ()
        "transform.apply_conversion_patterns.dialect_to_llvm"() <{dialect_name = "memref"}> : () -> ()
        "transform.apply_conversion_patterns.gpu.gpu_to_nvvm"() <{benefit = 10 : i16}> : () -> ()
        "transform.apply_conversion_patterns.gpu.gpu_wmma_to_nvvm"() : () -> ()
        "transform.apply_conversion_patterns.gpu.gpu_subgroup_reduce_to_nvvm"() {has_redux = true} : () -> ()
        "transform.apply_conversion_patterns.nvgpu.nvgpu_to_nvvm"() : () -> ()
      }, {
        "transform.apply_conversion_patterns.memref.memref_to_llvm_type_converter"() <{index_bitwidth = 32 : i64}> {use_opaque_pointers = true} : () -> ()
      }) : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_7 {
            input: r#"gpu.module @test_module_cluster_block_ops {
  gpu.func @kernel_with_cluster_size(%arg0: !llvm.ptr) kernel attributes {known_cluster_size = array<i32: 8, 4, 2>} {
    %0 = gpu.cluster_block_id x
    %1 = gpu.cluster_block_id y
    %2 = gpu.cluster_block_id z
    %3 = gpu.cluster_dim_blocks x
    %4 = gpu.cluster_dim_blocks y
    %5 = gpu.cluster_dim_blocks z

    %6 = arith.addi %0, %1 : index
    %7 = arith.addi %6, %2 : index
    %8 = arith.addi %7, %3 : index
    %9 = arith.addi %8, %4 : index
    %10 = arith.addi %9, %5 : index
    %11 = arith.index_cast %10 : index to i64
    llvm.store %11, %arg0 : i64, !llvm.ptr
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module_cluster_block_ops {
    gpu.func @kernel_with_cluster_size(%arg0: !llvm.ptr) kernel attributes {known_cluster_size = array<i32: 8, 4, 2>} {
      %cluster_block_id_x = gpu.cluster_block_id x
      %cluster_block_id_y = gpu.cluster_block_id y
      %cluster_block_id_z = gpu.cluster_block_id z
      %cluster_dim_blocks_x = gpu.cluster_dim_blocks x
      %cluster_dim_blocks_y = gpu.cluster_dim_blocks y
      %cluster_dim_blocks_z = gpu.cluster_dim_blocks z
      %0 = arith.addi %cluster_block_id_x, %cluster_block_id_y : index
      %1 = arith.addi %0, %cluster_block_id_z : index
      %2 = arith.addi %1, %cluster_dim_blocks_x : index
      %3 = arith.addi %2, %cluster_dim_blocks_y : index
      %4 = arith.addi %3, %cluster_dim_blocks_z : index
      %5 = arith.index_cast %4 : index to i64
      llvm.store %5, %arg0 : i64, !llvm.ptr
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_cluster_block_ops"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr) -> (), kernel, known_cluster_size = array<i32: 8, 4, 2>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %0 = "gpu.cluster_block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.cluster_block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.cluster_block_id"() <{dimension = #gpu<dim z>}> : () -> index
      %3 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim x>}> : () -> index
      %4 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim y>}> : () -> index
      %5 = "gpu.cluster_dim_blocks"() <{dimension = #gpu<dim z>}> : () -> index
      %6 = "arith.addi"(%0, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %7 = "arith.addi"(%6, %2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %8 = "arith.addi"(%7, %3) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %9 = "arith.addi"(%8, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %10 = "arith.addi"(%9, %5) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %11 = "arith.index_cast"(%10) : (index) -> i64
      "llvm.store"(%11, %arg0) <{ordering = 0 : i64}> : (i64, !llvm.ptr) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_with_cluster_size"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_8 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>
} {
  func.func @builtin() {
    %c0 = arith.constant 1 : index
    gpu.launch_func @kernels::@builtin_global_id_x
        blocks in (%c0, %c0, %c0) threads in (%c0, %c0, %c0)
    return
  }

  // INDEX32-LABEL:  spirv.module @{{.*}} Logical GLSL450
  // INDEX32: spirv.GlobalVariable [[GLOBALINVOCATIONID:@.*]] built_in("GlobalInvocationId") : !spirv.ptr<vector<3xi32>, Input>
  gpu.module @kernels {
    gpu.func @builtin_global_id_x() kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      // INDEX32: [[ADDRESS:%.*]] = spirv.mlir.addressof [[GLOBALINVOCATIONID]]
      // INDEX32-NEXT: [[VEC:%.*]] = spirv.Load "Input" [[ADDRESS]]
      // INDEX32-NEXT: {{%.*}} = spirv.CompositeExtract [[VEC]]{{\[}}0 : i32{{\]}}
      %0 = gpu.global_id x
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} {
  func.func @builtin() {
    %c1 = arith.constant 1 : index
    gpu.launch_func  @kernels::@builtin_global_id_x blocks in (%c1, %c1, %c1) threads in (%c1, %c1, %c1)  
    return
  }
  gpu.module @kernels {
    gpu.func @builtin_global_id_x() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %global_id_x = gpu.global_id x
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "builtin"}> ({
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "gpu.launch_func"(%1, %1, %1, %1, %1, %1) <{kernel = @kernels::@builtin_global_id_x, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0>}> : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "gpu.global_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "builtin_global_id_x"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader, Int64], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_9 {
            input: r#"// Lowering of subgroup query operations



gpu.module @subgroup_operations {
  func.func @gpu_subgroup() {
    %0 = gpu.subgroup_id : index
    %1 = gpu.lane_id
    %2 = gpu.num_subgroups : index
    %3 = gpu.subgroup_size : index
    return
  }
}
"#,
            custom: r#"module {
  gpu.module @subgroup_operations {
    func.func @gpu_subgroup() {
      %0 = gpu.subgroup_id : index
      %1 = gpu.lane_id
      %2 = gpu.num_subgroups : index
      %3 = gpu.subgroup_size : index
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "subgroup_operations"}> ({
    "func.func"() <{function_type = () -> (), sym_name = "gpu_subgroup"}> ({
      %0 = "gpu.subgroup_id"() : () -> index
      %1 = "gpu.lane_id"() : () -> index
      %2 = "gpu.num_subgroups"() : () -> index
      %3 = "gpu.subgroup_size"() : () -> index
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_10 {
            input: r#"gpu.module @test_module {
  gpu.func @gpu_all_reduce_region() {
    %arg0 = arith.constant 1 : i32
    // TODO: Check full IR expansion once lowering has settled.
    %result = gpu.all_reduce %arg0 uniform {
    ^bb(%lhs : i32, %rhs : i32):
      %xor = arith.xori %lhs, %rhs : i32
      "gpu.yield"(%xor) : (i32) -> ()
    } : (i32) -> (i32)
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    gpu.func @gpu_all_reduce_region() {
      %c1_i32 = arith.constant 1 : i32
      %0 = gpu.all_reduce  %c1_i32 uniform {
      ^bb0(%arg0: i32, %arg1: i32):
        %1 = arith.xori %arg0, %arg1 : i32
        gpu.yield %1 : i32
      } : (i32) -> i32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %1 = "gpu.all_reduce"(%0) <{uniform}> ({
      ^bb0(%arg0: i32, %arg1: i32):
        %2 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32
        "gpu.yield"(%2) : (i32) -> ()
      }) : (i32) -> i32
      "gpu.return"() : () -> ()
    }) {sym_name = "gpu_all_reduce_region"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_11 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @ballot_i32() kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>} {
    %c1 = arith.constant 1 : index
    %lane_id = gpu.lane_id
    %pred = arith.cmpi ult, %lane_id, %c1 : index

    %result = gpu.ballot %pred : i32
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @ballot_i32() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>} {
      %c1 = arith.constant 1 : index
      %0 = gpu.lane_id
      %1 = arith.cmpi ult, %0, %c1 : index
      %2 = gpu.ballot %1 : i32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 1 : index}> : () -> index
      %1 = "gpu.lane_id"() : () -> index
      %2 = "arith.cmpi"(%1, %0) <{predicate = 6 : i64}> : (index, index) -> i1
      %3 = "gpu.ballot"(%2) : (i1) -> i32
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>, sym_name = "ballot_i32"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_12 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier], []>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @named_barrier(%member_count : i32) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>} {
      %nb = gpu.initialize_named_barrier %member_count : i32 -> !gpu.named_barrier
      gpu.barrier named(%nb : !gpu.named_barrier)
      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @named_barrier(%arg0: i32) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>} {
      %0 = gpu.initialize_named_barrier %arg0 : i32 -> !gpu.named_barrier
      gpu.barrier named(%0 : !gpu.named_barrier)
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (i32) -> (), kernel}> ({
    ^bb0(%arg0: i32):
      %0 = "gpu.initialize_named_barrier"(%arg0) : (i32) -> !gpu.named_barrier
      "gpu.barrier"(%0) <{scope = #gpu.barrier_scope<workgroup>}> : (!gpu.named_barrier) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>, sym_name = "named_barrier"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.1, [Kernel, Addresses, NamedBarrier], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_13 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Groups, GroupNonUniformArithmetic, GroupNonUniformBallot], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @argmax(%input : memref<4xf32>, %output : memref<i32>) kernel
      attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>} {
      %cst_0_idx = arith.constant 0 : index
      %cst_1_i32 = arith.constant 1 : i32
      %cst_1_idx = arith.constant 1 : index
      %cst_32 = arith.constant 32 : i32
      %num_batches = arith.divui %cst_1_i32, %cst_32 : i32
      %tx = gpu.thread_id x
      %tx_i32 = index.castu %tx : index to i32
      %ub = index.castu %num_batches : i32 to index
      %lane_res_init = arith.constant 0 : i32
      %lane_max_init = memref.load %input[%tx] : memref<4xf32>

      %lane_res, %lane_max = scf.for %iter = %cst_1_idx to %ub step %cst_1_idx
      iter_args(%lane_res_iter = %lane_res_init, %lane_max_iter = %lane_max_init) -> (i32, f32) {
        %iter_i32 = index.castu %iter : index to i32
        %mul = arith.muli %cst_32, %iter_i32 : i32
        %idx_i32 = arith.addi %mul, %tx_i32 : i32
        %idx = index.castu %idx_i32 : i32 to index
        %elem = memref.load %input[%idx] : memref<4xf32>
        %gt = arith.cmpf ogt, %elem, %lane_max_iter : f32
        %lane_res_next = arith.select %gt, %idx_i32, %lane_res_iter : i32
        %lane_max_next = arith.select %gt, %elem, %lane_max_iter : f32
        scf.yield %lane_res_next, %lane_max_next : i32, f32
      }

      %subgroup_max = gpu.subgroup_reduce maximumf %lane_max : (f32) -> (f32)
      %eq = arith.cmpf oeq, %lane_max, %subgroup_max : f32
      %ballot = spirv.GroupNonUniformBallot <Subgroup> %eq : vector<4xi32>
      %lsb = spirv.GroupNonUniformBallotFindLSB <Subgroup> %ballot : vector<4xi32>, i32
      %cond = arith.cmpi eq, %cst_1_i32, %tx_i32 : i32

      scf.if %cond {
        memref.store %lane_res, %output[] : memref<i32>
      }

      gpu.return
    }
  }
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Groups, GroupNonUniformArithmetic, GroupNonUniformBallot], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @argmax(%arg0: memref<4xf32>, %arg1: memref<i32>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>} {
      %c0 = arith.constant 0 : index
      %c1_i32 = arith.constant 1 : i32
      %c1 = arith.constant 1 : index
      %c32_i32 = arith.constant 32 : i32
      %0 = arith.divui %c1_i32, %c32_i32 : i32
      %thread_id_x = gpu.thread_id x
      %1 = index.castu %thread_id_x : index to i32
      %2 = index.castu %0 : i32 to index
      %c0_i32 = arith.constant 0 : i32
      %3 = memref.load %arg0[%thread_id_x] : memref<4xf32>
      %4:2 = scf.for %arg2 = %c1 to %2 step %c1 iter_args(%arg3 = %c0_i32, %arg4 = %3) -> (i32, f32) {
        %10 = index.castu %arg2 : index to i32
        %11 = arith.muli %c32_i32, %10 : i32
        %12 = arith.addi %11, %1 : i32
        %13 = index.castu %12 : i32 to index
        %14 = memref.load %arg0[%13] : memref<4xf32>
        %15 = arith.cmpf ogt, %14, %arg4 : f32
        %16 = arith.select %15, %12, %arg3 : i32
        %17 = arith.select %15, %14, %arg4 : f32
        scf.yield %16, %17 : i32, f32
      }
      %5 = gpu.subgroup_reduce maximumf %4#1 : (f32) -> f32
      %6 = arith.cmpf oeq, %4#1, %5 : f32
      %7 = spirv.GroupNonUniformBallot <Subgroup> %6 : vector<4xi32>
      %8 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %7 : vector<4xi32>, i32
      %9 = arith.cmpi eq, %c1_i32, %1 : i32
      scf.if %9 {
        memref.store %4#0, %arg1[] : memref<i32>
      }
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (memref<4xf32>, memref<i32>) -> (), kernel}> ({
    ^bb0(%arg0: memref<4xf32>, %arg1: memref<i32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %2 = "arith.constant"() <{value = 1 : index}> : () -> index
      %3 = "arith.constant"() <{value = 32 : i32}> : () -> i32
      %4 = "arith.divui"(%1, %3) : (i32, i32) -> i32
      %5 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %6 = "index.castu"(%5) : (index) -> i32
      %7 = "index.castu"(%4) : (i32) -> index
      %8 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %9 = "memref.load"(%arg0, %5) : (memref<4xf32>, index) -> f32
      %10:2 = "scf.for"(%2, %7, %2, %8, %9) ({
      ^bb0(%arg2: index, %arg3: i32, %arg4: f32):
        %16 = "index.castu"(%arg2) : (index) -> i32
        %17 = "arith.muli"(%3, %16) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %18 = "arith.addi"(%17, %6) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %19 = "index.castu"(%18) : (i32) -> index
        %20 = "memref.load"(%arg0, %19) : (memref<4xf32>, index) -> f32
        %21 = "arith.cmpf"(%20, %arg4) <{fastmath = #arith.fastmath<none>, predicate = 2 : i64}> : (f32, f32) -> i1
        %22 = "arith.select"(%21, %18, %arg3) : (i1, i32, i32) -> i32
        %23 = "arith.select"(%21, %20, %arg4) : (i1, f32, f32) -> f32
        "scf.yield"(%22, %23) : (i32, f32) -> ()
      }) : (index, index, index, i32, f32) -> (i32, f32)
      %11 = "gpu.subgroup_reduce"(%10#1) <{cluster_stride = 1 : i32, op = #gpu<all_reduce_op maximumf>}> : (f32) -> f32
      %12 = "arith.cmpf"(%10#1, %11) <{fastmath = #arith.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
      %13 = "spirv.GroupNonUniformBallot"(%12) <{execution_scope = #spirv.scope<Subgroup>}> : (i1) -> vector<4xi32>
      %14 = "spirv.GroupNonUniformBallotFindLSB"(%13) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xi32>) -> i32
      %15 = "arith.cmpi"(%1, %6) <{predicate = 0 : i64}> : (i32, i32) -> i1
      "scf.if"(%15) ({
        "memref.store"(%10#0, %arg1) : (i32, memref<i32>) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [32, 1, 1]>, sym_name = "argmax"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, Groups, GroupNonUniformArithmetic, GroupNonUniformBallot], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_14 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.4, [Shader, GroupNonUniformRotateKHR], []>,
    #spirv.resource_limits<subgroup_size = 16>>
} {

gpu.module @kernels {
  gpu.func @rotate() kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %val = arith.constant 42.0 : f32

    %result, %valid = gpu.rotate %val, 4, 16 : f32
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.4, [Shader, GroupNonUniformRotateKHR], []>, #spirv.resource_limits<subgroup_size = 16>>} {
  gpu.module @kernels {
    gpu.func @rotate() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %cst = arith.constant 4.200000e+01 : f32
      %rotateResult, %valid = gpu.rotate %cst, 4, 16 : f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      %1:2 = "gpu.rotate"(%0) <{offset = 4 : i32, width = 16 : i32}> : (f32) -> (f32, i1)
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "rotate"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.4, [Shader, GroupNonUniformRotateKHR], []>, #spirv.resource_limits<subgroup_size = 16>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_15 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>
} {

gpu.module @kernels {
  gpu.func @broadcast_first_active_lane() kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %val = arith.constant 42.0 : f32

    %result = gpu.subgroup_broadcast %val, first_active_lane : f32
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @broadcast_first_active_lane() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %cst = arith.constant 4.200000e+01 : f32
      %0 = gpu.subgroup_broadcast %cst, first_active_lane : f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      %1 = "gpu.subgroup_broadcast"(%0) <{broadcast_type = #gpu<broadcast first_active_lane>}> : (f32) -> f32
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "broadcast_first_active_lane"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.3, [Shader, GroupNonUniformBallot], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_16 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.4, [Shader, GroupNonUniformShuffle], []>, #spirv.resource_limits<subgroup_size = 16>>
} {

gpu.module @kernels {
  gpu.func @shuffle_xor() kernel
    attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
    %mask = arith.constant 8 : i32
    %width = arith.constant 16 : i32
    %val = arith.constant 42.0 : f32

    %result, %valid = gpu.shuffle xor %val, %mask, %width : f32
    gpu.return
  }
}

}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.4, [Shader, GroupNonUniformShuffle], []>, #spirv.resource_limits<subgroup_size = 16>>} {
  gpu.module @kernels {
    gpu.func @shuffle_xor() kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>} {
      %c8_i32 = arith.constant 8 : i32
      %c16_i32 = arith.constant 16 : i32
      %cst = arith.constant 4.200000e+01 : f32
      %shuffleResult, %valid = gpu.shuffle xor %cst, %c8_i32, %c16_i32 : f32
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 8 : i32}> : () -> i32
      %1 = "arith.constant"() <{value = 16 : i32}> : () -> i32
      %2 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
      %3:2 = "gpu.shuffle"(%2, %0, %1) <{mode = #gpu<shuffle_mode xor>}> : (f32, i32, i32) -> (f32, i1)
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [16, 1, 1]>, sym_name = "shuffle_xor"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.4, [Shader, GroupNonUniformShuffle], []>, #spirv.resource_limits<subgroup_size = 16>>} : () -> ()

"#,
        }
        accept gpu_dialect_cover_17 {
            input: r#"// Run the test cases without distributing ops to test default lowering. Run
// everything on the same thread.

// Run the same test cases with distribution and propagation.


func.func @gpu_func(%arg1: memref<32xf32>, %arg2: memref<32xf32>) {
  %c1 = arith.constant 1 : index
  %c0 = arith.constant 0 : index
  %c32 = arith.constant 32 : index
  %cst = arith.constant 0.000000e+00 : f32
  gpu.launch blocks(%arg3, %arg4, %arg5)
  in (%arg9 = %c1, %arg10 = %c1, %arg11 = %c1)
  threads(%arg6, %arg7, %arg8) in (%arg12 = %c32, %arg13 = %c1, %arg14 = %c1) {
    gpu.warp_execute_on_lane_0(%arg6)[32] {
      %0 = vector.transfer_read %arg1[%c0], %cst {in_bounds = [true]} : memref<32xf32>, vector<32xf32>
      %1 = vector.transfer_read %arg2[%c0], %cst {in_bound = [true]} : memref<32xf32>, vector<32xf32>
      %2 = arith.addf %0, %1 : vector<32xf32>
      vector.transfer_write %2, %arg1[%c0] {in_bounds = [true]} : vector<32xf32>, memref<32xf32>
    }
    gpu.terminator
  }
  return
}
func.func @main() {
  %cst = arith.constant 0.000000e+00 : f32
  %c0 = arith.constant 0 : index
  %0 = memref.alloc() : memref<32xf32>
  %1 = memref.alloc() : memref<32xf32>
  %cst_1 = arith.constant dense<[
    0.0,  1.0,  2.0,  3.0,  4.0,  5.0,  6.0,  7.0,
    8.0,  9.0,  10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
    16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0,
    24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0]> : vector<32xf32>
  %cst_2 = arith.constant dense<2.000000e+00> : vector<32xf32>
  // init the buffers.
  vector.transfer_write %cst_1, %0[%c0] {in_bounds = [true]} : vector<32xf32>, memref<32xf32>
  vector.transfer_write %cst_2, %1[%c0] {in_bounds = [true]} : vector<32xf32>, memref<32xf32>
  %3 = memref.cast %0 : memref<32xf32> to memref<*xf32>
  gpu.host_register %3 : memref<*xf32>
  %5 = memref.cast %1 : memref<32xf32> to memref<*xf32>
  gpu.host_register %5 : memref<*xf32>
  call @gpu_func(%0, %1) : (memref<32xf32>, memref<32xf32>) -> ()
  %6 = vector.transfer_read %0[%c0], %cst : memref<32xf32>, vector<32xf32>
  vector.print %6 : vector<32xf32>
  return
}
"#,
            custom: r#"module {
  func.func @gpu_func(%arg0: memref<32xf32>, %arg1: memref<32xf32>) {
    %c1 = arith.constant 1 : index
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %cst = arith.constant 0.000000e+00 : f32
    gpu.launch blocks(%arg2, %arg3, %arg4) in (%arg8 = %c1, %arg9 = %c1, %arg10 = %c1) threads(%arg5, %arg6, %arg7) in (%arg11 = %c32, %arg12 = %c1, %arg13 = %c1) {
      gpu.warp_execute_on_lane_0(%arg5)[32] {
        %0 = vector.transfer_read %arg0[%c0], %cst {in_bounds = [true]} : memref<32xf32>, vector<32xf32>
        %1 = vector.transfer_read %arg1[%c0], %cst {in_bound = [true]} : memref<32xf32>, vector<32xf32>
        %2 = arith.addf %0, %1 : vector<32xf32>
        vector.transfer_write %2, %arg0[%c0] {in_bounds = [true]} : vector<32xf32>, memref<32xf32>
      }
      gpu.terminator
    }
    return
  }
  func.func @main() {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<32xf32>
    %alloc_0 = memref.alloc() : memref<32xf32>
    %cst_1 = arith.constant dense<[0.000000e+00, 1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01, 1.700000e+01, 1.800000e+01, 1.900000e+01, 2.000000e+01, 2.100000e+01, 2.200000e+01, 2.300000e+01, 2.400000e+01, 2.500000e+01, 2.600000e+01, 2.700000e+01, 2.800000e+01, 2.900000e+01, 3.000000e+01, 3.100000e+01]> : vector<32xf32>
    %cst_2 = arith.constant dense<2.000000e+00> : vector<32xf32>
    vector.transfer_write %cst_1, %alloc[%c0] {in_bounds = [true]} : vector<32xf32>, memref<32xf32>
    vector.transfer_write %cst_2, %alloc_0[%c0] {in_bounds = [true]} : vector<32xf32>, memref<32xf32>
    %cast = memref.cast %alloc : memref<32xf32> to memref<*xf32>
    gpu.host_register %cast : memref<*xf32>
    %cast_3 = memref.cast %alloc_0 : memref<32xf32> to memref<*xf32>
    gpu.host_register %cast_3 : memref<*xf32>
    call @gpu_func(%alloc, %alloc_0) : (memref<32xf32>, memref<32xf32>) -> ()
    %0 = vector.transfer_read %alloc[%c0], %cst : memref<32xf32>, vector<32xf32>
    vector.print %0 : vector<32xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<32xf32>, memref<32xf32>) -> (), sym_name = "gpu_func"}> ({
  ^bb0(%arg0: memref<32xf32>, %arg1: memref<32xf32>):
    %9 = "arith.constant"() <{value = 1 : index}> : () -> index
    %10 = "arith.constant"() <{value = 0 : index}> : () -> index
    %11 = "arith.constant"() <{value = 32 : index}> : () -> index
    %12 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "gpu.launch"(%9, %9, %9, %11, %9, %9) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index):
      "gpu.warp_execute_on_lane_0"(%arg5) <{warp_size = 32 : i64}> ({
        %13 = "vector.transfer_read"(%arg0, %10, %12) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<32xf32>, index, f32) -> vector<32xf32>
        %14 = "vector.transfer_read"(%arg1, %10, %12) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> {in_bound = [true]} : (memref<32xf32>, index, f32) -> vector<32xf32>
        %15 = "arith.addf"(%13, %14) <{fastmath = #arith.fastmath<none>}> : (vector<32xf32>, vector<32xf32>) -> vector<32xf32>
        "vector.transfer_write"(%15, %arg0, %10) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<32xf32>, memref<32xf32>, index) -> ()
        "gpu.yield"() : () -> ()
      }) : (index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32xf32>
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32xf32>
    %4 = "arith.constant"() <{value = dense<[0.000000e+00, 1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01, 1.700000e+01, 1.800000e+01, 1.900000e+01, 2.000000e+01, 2.100000e+01, 2.200000e+01, 2.300000e+01, 2.400000e+01, 2.500000e+01, 2.600000e+01, 2.700000e+01, 2.800000e+01, 2.900000e+01, 3.000000e+01, 3.100000e+01]> : vector<32xf32>}> : () -> vector<32xf32>
    %5 = "arith.constant"() <{value = dense<2.000000e+00> : vector<32xf32>}> : () -> vector<32xf32>
    "vector.transfer_write"(%4, %2, %1) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<32xf32>, memref<32xf32>, index) -> ()
    "vector.transfer_write"(%5, %3, %1) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<32xf32>, memref<32xf32>, index) -> ()
    %6 = "memref.cast"(%2) : (memref<32xf32>) -> memref<*xf32>
    "gpu.host_register"(%6) : (memref<*xf32>) -> ()
    %7 = "memref.cast"(%3) : (memref<32xf32>) -> memref<*xf32>
    "gpu.host_register"(%7) : (memref<*xf32>) -> ()
    "func.call"(%2, %3) <{callee = @gpu_func}> : (memref<32xf32>, memref<32xf32>) -> ()
    %8 = "vector.transfer_read"(%2, %1, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (memref<32xf32>, index, f32) -> vector<32xf32>
    "vector.print"(%8) <{punctuation = #vector.punctuation<newline>}> : (vector<32xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_18 {
            input: r#"// Checking the translation of `gpu.launch_fun` with an async dependency.
module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#rocdl.target, "BLOB">]
  llvm.func @foo(%stream : !llvm.ptr) {
    %0 = llvm.mlir.constant(8 : index) : i64
    gpu.launch_func <%stream : !llvm.ptr> @kernel_module::@kernel blocks in (%0, %0, %0) threads in (%0, %0, %0) : i64
    llvm.return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  gpu.binary @kernel_module  [#gpu.object<#rocdl.target, "BLOB">]
  llvm.func @foo(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(8 : index) : i64
    gpu.launch_func <%arg0 : !llvm.ptr> @kernel_module::@kernel blocks in (%0, %0, %0) threads in (%0, %0, %0) : i64 
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.binary"() <{objects = [#gpu.object<#rocdl.target, "BLOB">], offloadingHandler = #gpu.select_object, sym_name = "kernel_module"}> : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 8 : index}> : () -> i64
    "gpu.launch_func"(%0, %0, %0, %0, %0, %0, %arg0) <{kernel = @kernel_module::@kernel, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1>}> : (i64, i64, i64, i64, i64, i64, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept gpu_dialect_cover_19 {
            input: r#"module attributes {gpu.container_module} {

  func.func @foo(%dst : memref<7xf32, 1>, %value : f32) {
    %t0 = gpu.wait async
    %t1 = gpu.memset async [%t0] %dst, %value : memref<7xf32, 1>, f32
    gpu.wait [%t1]
    return
  }
}

module attributes {gpu.container_module} {

  func.func @foo16(%dst : memref<7xf16, 1>, %value : f16) {
    %t0 = gpu.wait async
    %t1 = gpu.memset async [%t0] %dst, %value : memref<7xf16, 1>, f16
    gpu.wait [%t1]
    return
  }
}
"#,
            custom: r#"module {
  module attributes {gpu.container_module} {
    func.func @foo(%arg0: memref<7xf32, 1>, %arg1: f32) {
      %0 = gpu.wait async
      %1 = gpu.memset async [%0] %arg0, %arg1 : memref<7xf32, 1>, f32
      gpu.wait [%1]
      return
    }
  }
  module attributes {gpu.container_module} {
    func.func @foo16(%arg0: memref<7xf16, 1>, %arg1: f16) {
      %0 = gpu.wait async
      %1 = gpu.memset async [%0] %arg0, %arg1 : memref<7xf16, 1>, f16
      gpu.wait [%1]
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() ({
    "func.func"() <{function_type = (memref<7xf32, 1>, f32) -> (), sym_name = "foo"}> ({
    ^bb0(%arg2: memref<7xf32, 1>, %arg3: f32):
      %2 = "gpu.wait"() : () -> !gpu.async.token
      %3 = "gpu.memset"(%2, %arg2, %arg3) : (!gpu.async.token, memref<7xf32, 1>, f32) -> !gpu.async.token
      "gpu.wait"(%3) : (!gpu.async.token) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) {gpu.container_module} : () -> ()
  "builtin.module"() ({
    "func.func"() <{function_type = (memref<7xf16, 1>, f16) -> (), sym_name = "foo16"}> ({
    ^bb0(%arg0: memref<7xf16, 1>, %arg1: f16):
      %0 = "gpu.wait"() : () -> !gpu.async.token
      %1 = "gpu.memset"(%0, %arg0, %arg1) : (!gpu.async.token, memref<7xf16, 1>, f16) -> !gpu.async.token
      "gpu.wait"(%1) : (!gpu.async.token) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) {gpu.container_module} : () -> ()
}) : () -> ()

"#,
        }
        accept gpu_dialect_cover_20 {
            input: r#"module attributes {gpu.container_module} {
  func.func @set_default_device(%arg0: i32) {
    gpu.set_default_device %arg0
    return
  }
}
"#,
            custom: r#"module attributes {gpu.container_module} {
  func.func @set_default_device(%arg0: i32) {
    gpu.set_default_device %arg0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "set_default_device"}> ({
  ^bb0(%arg0: i32):
    "gpu.set_default_device"(%arg0) : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept gpu_dialect_cover_21 {
            input: r#"%cDimX = gpu.cluster_dim x

func.func @f(%dep: !gpu.async.token, %rows: index, %cols: index, %nnz: index, %idxs: memref<?xindex>, %values: memref<?xf64>) {
  %spmat, %token = gpu.create_coo_aos async [%dep] %rows, %cols, %nnz, %idxs,
      %values : memref<?xindex>, memref<?xf64>
  return
}
"#,
            custom: r#"module {
  %cluster_dim_x = gpu.cluster_dim x
  func.func @f(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>) {
    %spmat, %asyncToken = gpu.create_coo_aos async [%arg0] %arg1, %arg2, %arg3, %arg4, %arg5 : memref<?xindex>, memref<?xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "gpu.cluster_dim"() <{dimension = #gpu<dim x>}> : () -> index
  "func.func"() <{function_type = (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !gpu.async.token, %arg1: index, %arg2: index, %arg3: index, %arg4: memref<?xindex>, %arg5: memref<?xf64>):
    %1:2 = "gpu.create_coo_aos"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) : (!gpu.async.token, index, index, index, memref<?xindex>, memref<?xf64>) -> (!gpu.sparse.spmat_handle, !gpu.async.token)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify gpu_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 3.144000e+02 : f32}> : () -> f32
    "gpu.launch_func"(%3, %3, %3, %3, %3, %3, %4, %5) <{kernel = @kernels1::@printf_args, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 2, 0>}> : (index, index, index, index, index, index, i32, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels1"}> ({
    "gpu.func"() <{function_type = (i32, f32) -> (), kernel}> ({
    ^bb0(%arg0: i32, %arg1: f32):
      %0 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.printf"(%arg0, %arg1, %2) <{format = "\0AHello, world : %d %f \0A Thread id: %d\0A"}> : (i32, f32, index) -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<>, sym_name = "printf_args"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Int8, Kernel], []>, #spirv.resource_limits<>>} : () -> ()

"#,
            error: r#"block with no terminator, has "gpu.printf"(%arg0, %arg1, %2) <{format = "\0AHello, world : %d %f \0A Thread id: %d\0A"}> : (i32, f32, index) -> ()"#,
        }
        reject_verify gpu_rule_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 3.144000e+02 : f32}> : () -> f32
    "gpu.launch_func"(%3, %3, %3, %3, %3, %3, %4, %5) <{kernel = @kernels1::@printf_args, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 2, 0>}> : (index, index, index, index, index, index, i32, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels1"}> ({
    "gpu.return"() : () -> ()
    "gpu.func"() <{function_type = (i32, f32) -> (), kernel}> ({
    ^bb0(%arg0: i32, %arg1: f32):
      %0 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.printf"(%arg0, %arg1, %2) <{format = "\0AHello, world : %d %f \0A Thread id: %d\0A"}> : (i32, f32, index) -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<>, sym_name = "printf_args"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Int8, Kernel], []>, #spirv.resource_limits<>>} : () -> ()

"#,
            error: r#"'gpu.return' op expects parent op 'gpu.func'"#,
        }
        reject_verify gpu_rule_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf32>
    %2 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "arith.constant"() <{value = 16 : index}> : () -> index
    %6 = "arith.constant"() <{value = 32 : index}> : () -> index
    %7 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%4, %5, %7) ({
    ^bb0(%arg14: index):
      "scf.for"(%4, %5, %7) ({
      ^bb0(%arg15: index):
        "memref.store"(%2, %0, %arg14, %arg15) : (f16, memref<16x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%4, %5, %7) ({
    ^bb0(%arg12: index):
      "scf.for"(%4, %5, %7) ({
      ^bb0(%arg13: index):
        "memref.store"(%3, %1, %arg12, %arg13) : (f32, memref<16x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %8 = "gpu.wait"() : () -> !gpu.async.token
    %9:2 = "gpu.alloc"(%8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<16x16xf16>, !gpu.async.token)
    %10:2 = "gpu.alloc"(%8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<16x16xf32>, !gpu.async.token)
    %11 = "gpu.memcpy"(%8, %9#0, %0) : (!gpu.async.token, memref<16x16xf16>, memref<16x16xf16>) -> !gpu.async.token
    %12 = "gpu.memcpy"(%8, %10#0, %1) : (!gpu.async.token, memref<16x16xf32>, memref<16x16xf32>) -> !gpu.async.token
    "gpu.launch"(%7, %7, %7, %6, %7, %7) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      %15 = "gpu.subgroup_mma_load_matrix"(%9#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "AOp">
      %16 = "gpu.subgroup_mma_load_matrix"(%9#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "BOp">
      %17 = "gpu.subgroup_mma_load_matrix"(%10#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf32>, index, index) -> !gpu.mma_matrix<16x16xf32, "COp">
      %18 = "gpu.subgroup_mma_compute"(%15, %16, %17) : (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf32, "COp">) -> !gpu.mma_matrix<16x16xf32, "COp">
      "gpu.subgroup_mma_store_matrix"(%18, %10#0, %4, %4) <{leadDimension = 16 : index}> : (!gpu.mma_matrix<16x16xf32, "COp">, memref<16x16xf32>, index, index) -> ()
      "gpu.printf"() <{format = "Success\0A"}> : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    %13 = "gpu.dealloc"(%8, %9#0) : (!gpu.async.token, memref<16x16xf16>) -> !gpu.async.token
    %14 = "gpu.dealloc"(%8, %10#0) : (!gpu.async.token, memref<16x16xf32>) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has "gpu.printf"() <{format = "Success\0A"}> : () -> ()"#,
        }
        reject_verify gpu_rule_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf32>
    %2 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "arith.constant"() <{value = 16 : index}> : () -> index
    %6 = "arith.constant"() <{value = 32 : index}> : () -> index
    %7 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%4, %5, %7) ({
    ^bb0(%arg14: index):
      "scf.for"(%4, %5, %7) ({
      ^bb0(%arg15: index):
        "memref.store"(%2, %0, %arg14, %arg15) : (f16, memref<16x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%4, %5, %7) ({
    ^bb0(%arg12: index):
      "scf.for"(%4, %5, %7) ({
      ^bb0(%arg13: index):
        "memref.store"(%3, %1, %arg12, %arg13) : (f32, memref<16x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %8 = "gpu.wait"() : () -> !gpu.async.token
    %9:2 = "gpu.alloc"(%8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<16x16xf16>, !gpu.async.token)
    %10:2 = "gpu.alloc"(%8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<16x16xf32>, !gpu.async.token)
    %11 = "gpu.memcpy"(%8, %9#0, %0) : (!gpu.async.token, memref<16x16xf16>, memref<16x16xf16>) -> !gpu.async.token
    %12 = "gpu.memcpy"(%8, %10#0, %1) : (!gpu.async.token, memref<16x16xf32>, memref<16x16xf32>) -> !gpu.async.token
    "gpu.terminator"() : () -> ()
    "gpu.launch"(%7, %7, %7, %6, %7, %7) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index):
      %15 = "gpu.subgroup_mma_load_matrix"(%9#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "AOp">
      %16 = "gpu.subgroup_mma_load_matrix"(%9#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf16>, index, index) -> !gpu.mma_matrix<16x16xf16, "BOp">
      %17 = "gpu.subgroup_mma_load_matrix"(%10#0, %4, %4) <{leadDimension = 16 : index}> : (memref<16x16xf32>, index, index) -> !gpu.mma_matrix<16x16xf32, "COp">
      %18 = "gpu.subgroup_mma_compute"(%15, %16, %17) : (!gpu.mma_matrix<16x16xf16, "AOp">, !gpu.mma_matrix<16x16xf16, "BOp">, !gpu.mma_matrix<16x16xf32, "COp">) -> !gpu.mma_matrix<16x16xf32, "COp">
      "gpu.subgroup_mma_store_matrix"(%18, %10#0, %4, %4) <{leadDimension = 16 : index}> : (!gpu.mma_matrix<16x16xf32, "COp">, memref<16x16xf32>, index, index) -> ()
      "gpu.printf"() <{format = "Success\0A"}> : () -> ()
    }) : (index, index, index, index, index, index) -> ()
    %13 = "gpu.dealloc"(%8, %9#0) : (!gpu.async.token, memref<16x16xf16>) -> !gpu.async.token
    %14 = "gpu.dealloc"(%8, %10#0) : (!gpu.async.token, memref<16x16xf32>) -> !gpu.async.token
    "gpu.wait"(%8) : (!gpu.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'gpu.terminator' op expects parent op 'gpu.launch'"#,
        }
        reject_verify gpu_rule_cover_4 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %1 = "gpu.all_reduce"(%0) <{uniform}> ({
      ^bb0(%arg0: i32, %arg1: i32):
        %2 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32
      }) : (i32) -> i32
      "gpu.return"() : () -> ()
    }) {sym_name = "gpu_all_reduce_region"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %1 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32"#,
        }
        reject_verify gpu_rule_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 3.144000e+02 : f32}> : () -> f32
    "gpu.launch_func"(%3, %3, %3, %3, %3, %3, %4, %5) <{kernel = @kernels1::@printf_args, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 2, 0>}> : (index, index, index, index, index, index, i32, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "gpu.module"() <{sym_name = "kernels1"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "gpu.func"() <{function_type = (i32, f32) -> (), kernel}> ({
    ^bb0(%arg0: i32, %arg1: f32):
      %0 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.printf"(%arg0, %arg1, %2) <{format = "\0AHello, world : %d %f \0A Thread id: %d\0A"}> : (i32, f32, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<>, sym_name = "printf_args"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Int8, Kernel], []>, #spirv.resource_limits<>>} : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify gpu_rule_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %3 = "arith.constant"() <{value = 1 : index}> : () -> index
    %4 = "arith.constant"() <{value = 100 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 3.144000e+02 : f32}> : () -> f32
    "gpu.launch_func"(%3, %3, %3, %3, %3, %3, %4, %5) <{kernel = @kernels1::@printf_args, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 2, 0>}> : (index, index, index, index, index, index, i32, f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "gpu.module"() <{sym_name = "kernels1"}> ({
    %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
    "gpu.func"() <{function_type = (i32, f32) -> (), kernel}> ({
    ^bb0(%arg0: i32, %arg1: f32):
      %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %0 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      "gpu.printf"(%arg0, %arg1, %2) <{format = "\0AHello, world : %d %f \0A Thread id: %d\0A"}> : (i32, f32, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<>, sym_name = "printf_args"} : () -> ()
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Addresses, Int8, Kernel], []>, #spirv.resource_limits<>>} : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
        reject_verify gpu_rule_cover_7 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %1 = "gpu.all_reduce"(%0) <{uniform}> ({
      ^bb0(%arg0: i32, %arg1: i32):
        %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %2 = "arith.xori"(%arg0, %arg1) : (i32, i32) -> i32
        "gpu.yield"(%2) : (i32) -> ()
      }) : (i32) -> i32
      "gpu.return"() : () -> ()
    }) {sym_name = "gpu_all_reduce_region"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
    }
}
