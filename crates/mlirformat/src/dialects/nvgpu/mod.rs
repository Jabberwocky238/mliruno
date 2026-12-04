//! The `nvgpu` dialect, as upstream's `NVGPUOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod _verify;
pub(crate) use _verify::Nvgpu as Rules;
mod device_async_copy;
pub use device_async_copy::*;
mod device_async_create_group;
pub use device_async_create_group::*;
mod device_async_wait;
pub use device_async_wait::*;
mod extf;
pub use extf::*;
mod ldmatrix;
pub use ldmatrix::*;
mod mbarrier_arrive;
pub use mbarrier_arrive::*;
mod mbarrier_arrive_expect_tx;
pub use mbarrier_arrive_expect_tx::*;
mod mbarrier_arrive_nocomplete;
pub use mbarrier_arrive_nocomplete::*;
mod mbarrier_create;
pub use mbarrier_create::*;
mod mbarrier_get;
pub use mbarrier_get::*;
mod mbarrier_init;
pub use mbarrier_init::*;
mod mbarrier_test_wait;
pub use mbarrier_test_wait::*;
mod mbarrier_try_wait_parity;
pub use mbarrier_try_wait_parity::*;
mod mma_sp_sync;
pub use mma_sp_sync::*;
mod mma_sync;
pub use mma_sync::*;
mod rcp;
pub use rcp::*;
mod tma_async_load;
pub use tma_async_load::*;
mod tma_async_store;
pub use tma_async_store::*;
mod tma_create_descriptor;
pub use tma_create_descriptor::*;
mod tma_fence_descriptor;
pub use tma_fence_descriptor::*;
mod tma_prefetch_descriptor;
pub use tma_prefetch_descriptor::*;
mod truncf;
pub use truncf::*;
mod warpgroup_generate_descriptor;
pub use warpgroup_generate_descriptor::*;
mod warpgroup_mma;
pub use warpgroup_mma::*;
mod warpgroup_mma_init_accumulator;
pub use warpgroup_mma_init_accumulator::*;
mod warpgroup_mma_store;
pub use warpgroup_mma_store::*;

/// The `nvgpu` dialect.
#[mlircontext::dialect(
    "nvgpu",
    ops = [
        DeviceAsyncCopyOp<'a>,
        DeviceAsyncCreateGroupOp<'a>,
        DeviceAsyncWaitOp<'a>,
        ExtfOp<'a>,
        LdMatrixOp<'a>,
        MBarrierArriveExpectTxOp<'a>,
        MBarrierArriveNoCompleteOp<'a>,
        MBarrierArriveOp<'a>,
        MBarrierCreateOp<'a>,
        MBarrierGetOp<'a>,
        MBarrierInitOp<'a>,
        MBarrierTestWaitOp<'a>,
        MBarrierTryWaitParityOp<'a>,
        MmaSparseSyncOp<'a>,
        MmaSyncOp<'a>,
        RcpOp<'a>,
        TmaAsyncLoadOp<'a>,
        TmaAsyncStoreOp<'a>,
        TmaCreateDescriptorOp<'a>,
        TmaFenceOp<'a>,
        TmaPrefetchOp<'a>,
        TruncfOp<'a>,
        WarpgroupGenerateDescriptorOp<'a>,
        WarpgroupMmaInitAccumulatorOp<'a>,
        WarpgroupMmaOp<'a>,
        WarpgroupMmaStoreOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum NvgpuDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept nvgpu_combined_0 {
            input: r#"func.func @abort_if_subview(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> vector<1x2xf16> {
  %shm = memref.alloc() : memref<128x32xf16, 3>
  %shmView = memref.subview %shm[0, 0][64, 32][1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x32xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shmView[%fragRow, %fragCol] {numTiles = 1 : i32, transpose = false}
      : memref<64x32xf16, 3> -> vector<1x2xf16>

  return %mat: vector<1x2xf16>
}
"#,
            custom: r#"module {
  func.func @abort_if_subview(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> vector<1x2xf16> {
    %alloc = memref.alloc() : memref<128x32xf16, 3>
    %subview = memref.subview %alloc[0, 0] [64, 32] [1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x32xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %subview[%arg5, %arg6] {numTiles = 1 : i32, transpose = false} : memref<64x32xf16, 3> -> vector<1x2xf16>
    return %2 : vector<1x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> vector<1x2xf16>, sym_name = "abort_if_subview"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x32xf16, 3>
    %1 = "memref.subview"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 64, 32>, static_strides = array<i64: 1, 1>}> : (memref<128x32xf16, 3>) -> memref<64x32xf16, 3>
    %2 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x32xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %3 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %4 = "nvgpu.ldmatrix"(%1, %arg5, %arg6) <{numTiles = 1 : i32, transpose = false}> : (memref<64x32xf16, 3>, index, index) -> vector<1x2xf16>
    "func.return"(%4) : (vector<1x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvgpu_combined_1 {
            input: r#"func.func @optimize_128x32xf16_32x128xf16(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> (vector<4x2xf16>, vector<4x2xf16>) {
  %shm = memref.alloc() : memref<128x32xf16, 3>
  %shmB = memref.alloc() : memref<32x128xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x32xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shm[%fragRow, %fragCol] {numTiles = 4 : i32, transpose = false}
      : memref<128x32xf16, 3> -> vector<4x2xf16>

  %2 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shmB[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<32x128xf16, 3>
  %3 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %matB = nvgpu.ldmatrix %shmB[%fragRow, %fragCol] {numTiles = 4 : i32, transpose = false}
      : memref<32x128xf16, 3> -> vector<4x2xf16>

  return %mat, %matB: vector<4x2xf16>, vector<4x2xf16>
}
"#,
            custom: r#"module {
  func.func @optimize_128x32xf16_32x128xf16(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> (vector<4x2xf16>, vector<4x2xf16>) {
    %alloc = memref.alloc() : memref<128x32xf16, 3>
    %alloc_0 = memref.alloc() : memref<32x128xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x32xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %alloc[%arg5, %arg6] {numTiles = 4 : i32, transpose = false} : memref<128x32xf16, 3> -> vector<4x2xf16>
    %3 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc_0[%arg3, %arg4], 8 : memref<128x128xf16> to memref<32x128xf16, 3>
    %4 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %5 = nvgpu.ldmatrix %alloc_0[%arg5, %arg6] {numTiles = 4 : i32, transpose = false} : memref<32x128xf16, 3> -> vector<4x2xf16>
    return %2, %5 : vector<4x2xf16>, vector<4x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> (vector<4x2xf16>, vector<4x2xf16>), sym_name = "optimize_128x32xf16_32x128xf16"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x32xf16, 3>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x128xf16, 3>
    %2 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x32xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %3 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %4 = "nvgpu.ldmatrix"(%0, %arg5, %arg6) <{numTiles = 4 : i32, transpose = false}> : (memref<128x32xf16, 3>, index, index) -> vector<4x2xf16>
    %5 = "nvgpu.device_async_copy"(%1, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<32x128xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %6 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %7 = "nvgpu.ldmatrix"(%1, %arg5, %arg6) <{numTiles = 4 : i32, transpose = false}> : (memref<32x128xf16, 3>, index, index) -> vector<4x2xf16>
    "func.return"(%4, %7) : (vector<4x2xf16>, vector<4x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvgpu_combined_2 {
            input: r#"func.func @small_column_size_f64(%arg0: memref<32x32xf64>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> f64 {
  %shm = memref.alloc() : memref<32x4xf64, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 2
      : memref<32x32xf64> to memref<32x4xf64, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %el = memref.load %shm[%fragRow, %fragCol] : memref<32x4xf64, 3>

  return %el: f64
}

func.func @too_small_column_size_f16(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> vector<1x2xf16> {
  %shm = memref.alloc() : memref<128x8xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x8xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shm[%fragRow, %fragCol] {numTiles = 1 : i32, transpose = false}
      : memref<128x8xf16, 3> -> vector<1x2xf16>

  return %mat: vector<1x2xf16>
}
"#,
            custom: r#"module {
  func.func @small_column_size_f64(%arg0: memref<32x32xf64>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> f64 {
    %alloc = memref.alloc() : memref<32x4xf64, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 2 : memref<32x32xf64> to memref<32x4xf64, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = memref.load %alloc[%arg5, %arg6] : memref<32x4xf64, 3>
    return %2 : f64
  }
  func.func @too_small_column_size_f16(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> vector<1x2xf16> {
    %alloc = memref.alloc() : memref<128x8xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x8xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %alloc[%arg5, %arg6] {numTiles = 1 : i32, transpose = false} : memref<128x8xf16, 3> -> vector<1x2xf16>
    return %2 : vector<1x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<32x32xf64>, index, index, index, index, index, index) -> f64, sym_name = "small_column_size_f64"}> ({
  ^bb0(%arg7: memref<32x32xf64>, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index):
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x4xf64, 3>
    %5 = "nvgpu.device_async_copy"(%4, %arg10, %arg11, %arg7, %arg8, %arg9) <{dstElements = 2 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<32x4xf64, 3>, index, index, memref<32x32xf64>, index, index) -> !nvgpu.device.async.token
    %6 = "nvgpu.device_async_create_group"(%5) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%6) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %7 = "memref.load"(%4, %arg12, %arg13) : (memref<32x4xf64, 3>, index, index) -> f64
    "func.return"(%7) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> vector<1x2xf16>, sym_name = "too_small_column_size_f16"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x8xf16, 3>
    %1 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x8xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %2 = "nvgpu.device_async_create_group"(%1) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%2) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %3 = "nvgpu.ldmatrix"(%0, %arg5, %arg6) <{numTiles = 1 : i32, transpose = false}> : (memref<128x8xf16, 3>, index, index) -> vector<1x2xf16>
    "func.return"(%3) : (vector<1x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvgpu_dialect_cover_0 {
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
    %cnd = arith.cmpi eq, %tidx, %c0 : index

    // Step 2. [GPU] Initialize mbarriers 
    nvgpu.mbarrier.init %barrier[%c0], %c1 : !barrierType
    nvgpu.mbarrier.init %barrier[%c1], %c1 : !barrierType
    
    // Step 3. [GPU] Prefetch TMA Descriptors to L1 Cache
    nvgpu.tma.prefetch.descriptor %descA : !lhsTensorMap
    nvgpu.tma.prefetch.descriptor %descB : !rhsTensorMap
    
    // Step 4.1 [GPU] TMA Load Pipeline 1       
    scf.if %cnd {
      %pipe = arith.constant 0 : index
      %lhsSlice = memref.view %dynsmem[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
      %halfFirst = memref.view %dynsmem[%c32768][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      %halfSecond = memref.view %dynsmem[%c40960][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.mbarrier.arrive.expect_tx %barrier[%pipe], %txcount : !barrierType        
      %dim = arith.muli %pipe, %c64 : index
      nvgpu.tma.async.load %descA[%dim, %c0], %barrier[%pipe] to %lhsSlice : !lhsTensorMap, !barrierType ->  memref<128x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %descB[%c0, %dim], %barrier[%pipe] to %halfFirst : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %descB[%c64, %dim], %barrier[%pipe] to %halfSecond : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
    }
    // Step 4.2 [GPU] TMA Load Pipeline 2
    scf.if %cnd {
      %pipe = arith.constant 1 : index
      %lhsSlice = memref.view %dynsmem[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
      %halfFirst = memref.view %dynsmem[%c49152][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      %halfSecond = memref.view %dynsmem[%c57344][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.mbarrier.arrive.expect_tx %barrier[%pipe], %txcount : !barrierType
      %dim = arith.muli %pipe, %c64 : index  
      nvgpu.tma.async.load %descA[%dim, %c0], %barrier[%pipe] to %lhsSlice : !lhsTensorMap, !barrierType ->  memref<128x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %descB[%c0, %dim], %barrier[%pipe] to %halfFirst : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
      nvgpu.tma.async.load %descB[%c64, %dim], %barrier[%pipe] to %halfSecond : !rhsTensorMap, !barrierType -> memref<64x64xf16, #gpu.address_space<workgroup>>
    }
    
    // Step 5. [GPU] Initiliaze accumulator matrix
    %14 = nvgpu.warpgroup.mma.init.accumulator -> <fragmented = vector<128x128xf32>>

    // Step 6. [GPU] Main Loop Starts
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
    
    // Step 7. Wait all to finish mma
    nvvm.wgmma.wait.group.sync.aligned 0

    // Step 8. [GPU] Epilogue, store fragmented register to shared memory
    %accShmem = memref.get_global @accShmem : memref<0xf32, 3>
    %accShmemPtr = memref.reinterpret_cast %accShmem to offset: [0], sizes: [128, 128], strides: [128, 1] : memref<0xf32, 3> to memref<128x128xf32, 3>
    nvgpu.warpgroup.mma.store %15, %accShmemPtr : <fragmented = vector<128x128xf32>> to memref<128x128xf32, 3>
    
    // Step 9. [GPU] Epilogue, shared memory to global memory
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
      %9 = arith.cmpi eq, %thread_id_x, %c0_12 : index
      nvgpu.mbarrier.init %8[%c0_12], %c1_11 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      nvgpu.mbarrier.init %8[%c1_11], %c1_11 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
      nvgpu.tma.prefetch.descriptor %3 : <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
      nvgpu.tma.prefetch.descriptor %4 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
      scf.if %9 {
        %c0_20 = arith.constant 0 : index
        %view_21 = memref.view %7[%c0_12][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
        %view_22 = memref.view %7[%c32768][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
        %view_23 = memref.view %7[%c40960][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.mbarrier.arrive.expect_tx %8[%c0_20], %c32768_18 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
        %15 = arith.muli %c0_20, %c64_10 : index
        nvgpu.tma.async.load %3[%15, %c0_12], %8[%c0_20] to %view_21 : <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<128x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %4[%c0_12, %15], %8[%c0_20] to %view_22 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %4[%c64_10, %15], %8[%c0_20] to %view_23 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
      }
      scf.if %9 {
        %c1_20 = arith.constant 1 : index
        %view_21 = memref.view %7[%c16384][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x64xf16, #gpu.address_space<workgroup>>
        %view_22 = memref.view %7[%c49152][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
        %view_23 = memref.view %7[%c57344][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.mbarrier.arrive.expect_tx %8[%c1_20], %c32768_18 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
        %15 = arith.muli %c1_20, %c64_10 : index
        nvgpu.tma.async.load %3[%15, %c0_12], %8[%c1_20] to %view_21 : <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<128x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %4[%c0_12, %15], %8[%c1_20] to %view_22 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %4[%c64_10, %15], %8[%c1_20] to %view_23 : <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2> -> memref<64x64xf16, #gpu.address_space<workgroup>>
      }
      %10 = nvgpu.warpgroup.mma.init.accumulator -> <fragmented = vector<128x128xf32>>
      %11 = scf.for %arg12 = %c0_12 to %c2 step %c1_11 iter_args(%arg13 = %10) -> (!nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) {
        %c10000000_20 = arith.constant 10000000 : index
        %false = arith.constant false
        nvgpu.mbarrier.try_wait.parity %8[%arg12], %false, %c10000000_20 : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>
        %subview = memref.subview %view[%arg12, 0, 0] [1, 128, 64] [1, 1, 1] : memref<2x128x64xf16, #gpu.address_space<workgroup>> to memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
        %subview_21 = memref.subview %view_19[%arg12, 0, 0] [1, 64, 128] [1, 1, 1] : memref<2x64x128xf16, #gpu.address_space<workgroup>> to memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>
        %15 = nvgpu.warpgroup.generate.descriptor %subview, %3 : memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>, <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none> -> <tensor = memref<128x64xf16, 3>>
        %16 = nvgpu.warpgroup.generate.descriptor %subview_21, %4 : memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>, <tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none> -> <tensor = memref<64x128xf16, 3>>
        %17 = nvgpu.warpgroup.mma %15, %16, %arg13 {transposeB} : <tensor = memref<128x64xf16, 3>>, <tensor = memref<64x128xf16, 3>>, <fragmented = vector<128x128xf32>> -> <fragmented = vector<128x128xf32>>
        scf.yield %17 : !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
      }
      nvvm.wgmma.wait.group.sync.aligned 0
      %12 = memref.get_global @accShmem : memref<0xf32, 3>
      %reinterpret_cast = memref.reinterpret_cast %12 to offset: [0], sizes: [128, 128], strides: [128, 1] : memref<0xf32, 3> to memref<128x128xf32, 3>
      nvgpu.warpgroup.mma.store %11, %reinterpret_cast : <fragmented = vector<128x128xf32>> to memref<128x128xf32, 3>
      %13 = arith.divui %thread_id_x, %c32_14 : index
      %14 = arith.remui %thread_id_x, %c32_14 : index
      scf.for %arg12 = %13 to %c128_13 step %c4 {
        %15 = arith.muli %14, %c4 : index
        %16 = vector.load %reinterpret_cast[%arg12, %15] : memref<128x128xf32, 3>, vector<4xf32>
        vector.store %16, %assume_align[%arg12, %15] : memref<128x128xf32>, vector<4xf32>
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
        %105 = "arith.muli"(%arg24, %7) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %106 = "arith.addi"(%105, %arg25) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %107 = "arith.divui"(%106, %6) : (index, index) -> index
        %108 = "arith.remui"(%107, %5) : (index, index) -> index
        %109 = "arith.index_cast"(%108) : (index) -> i32
        %110 = "arith.sitofp"(%109) : (i32) -> f16
        "memref.store"(%110, %12, %arg24, %arg25) : (f16, memref<128x128xf16>, index, index) -> ()
        %111 = "arith.muli"(%arg25, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %112 = "arith.addi"(%111, %arg24) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %113 = "arith.divui"(%112, %6) : (index, index) -> index
        %114 = "arith.remui"(%113, %5) : (index, index) -> index
        %115 = "arith.index_cast"(%114) : (index) -> i32
        %116 = "arith.sitofp"(%115) : (i32) -> f16
        "memref.store"(%116, %11, %arg25, %arg24) : (f16, memref<128x128xf16>, index, index) -> ()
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
      %79 = "arith.cmpi"(%74, %62) <{predicate = 0 : i64}> : (index, index) -> i1
      "nvgpu.mbarrier.init"(%78, %60, %62) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index) -> ()
      "nvgpu.mbarrier.init"(%78, %60, %60) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index) -> ()
      "nvgpu.tma.prefetch.descriptor"(%23) : (!nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> ()
      "nvgpu.tma.prefetch.descriptor"(%24) : (!nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> ()
      "scf.if"(%79) ({
        %100 = "arith.constant"() <{value = 0 : index}> : () -> index
        %101 = "memref.view"(%75, %62) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x64xf16, #gpu.address_space<workgroup>>
        %102 = "memref.view"(%75, %51) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
        %103 = "memref.view"(%75, %73) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
        "nvgpu.mbarrier.arrive.expect_tx"(%78, %68, %100) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index) -> ()
        %104 = "arith.muli"(%100, %59) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "nvgpu.tma.async.load"(%101, %78, %23, %104, %62, %100) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<128x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "nvgpu.tma.async.load"(%102, %78, %24, %62, %104, %100) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "nvgpu.tma.async.load"(%103, %78, %24, %59, %104, %100) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "scf.if"(%79) ({
        %95 = "arith.constant"() <{value = 1 : index}> : () -> index
        %96 = "memref.view"(%75, %70) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x64xf16, #gpu.address_space<workgroup>>
        %97 = "memref.view"(%75, %71) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
        %98 = "memref.view"(%75, %72) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<64x64xf16, #gpu.address_space<workgroup>>
        "nvgpu.mbarrier.arrive.expect_tx"(%78, %68, %95) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, index, index) -> ()
        %99 = "arith.muli"(%95, %59) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "nvgpu.tma.async.load"(%96, %78, %23, %99, %62, %95) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<128x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "nvgpu.tma.async.load"(%97, %78, %24, %62, %99, %95) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "nvgpu.tma.async.load"(%98, %78, %24, %59, %99, %95) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 0, 0>}> : (memref<64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>, index, index, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %80 = "nvgpu.warpgroup.mma.init.accumulator"() : () -> !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
      %81 = "scf.for"(%62, %61, %60, %80) ({
      ^bb0(%arg22: index, %arg23: !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>):
        %88 = "arith.constant"() <{value = 10000000 : index}> : () -> index
        %89 = "arith.constant"() <{value = false}> : () -> i1
        "nvgpu.mbarrier.try_wait.parity"(%78, %89, %88, %arg22) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 2>, i1, index, index) -> ()
        %90 = "memref.subview"(%76, %arg22) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0, 0>, static_sizes = array<i64: 1, 128, 64>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x128x64xf16, #gpu.address_space<workgroup>>, index) -> memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
        %91 = "memref.subview"(%77, %arg22) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0, 0>, static_sizes = array<i64: 1, 64, 128>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x64x128xf16, #gpu.address_space<workgroup>>, index) -> memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>
        %92 = "nvgpu.warpgroup.generate.descriptor"(%90, %23) : (memref<128x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
        %93 = "nvgpu.warpgroup.generate.descriptor"(%91, %24) : (memref<64x128xf16, strided<[128, 1], offset: ?>, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> !nvgpu.warpgroup.descriptor<tensor = memref<64x128xf16, 3>>
        %94 = "nvgpu.warpgroup.mma"(%92, %93, %arg23) <{transposeB}> : (!nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>, !nvgpu.warpgroup.descriptor<tensor = memref<64x128xf16, 3>>, !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) -> !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
        "scf.yield"(%94) : (!nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) -> ()
      }) : (index, index, index, !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>) -> !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
      "nvvm.wgmma.wait.group.sync.aligned"() <{group = 0 : i64}> : () -> ()
      %82 = "memref.get_global"() <{name = @accShmem}> : () -> memref<0xf32, 3>
      %83 = "memref.reinterpret_cast"(%82) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 128, 128>, static_strides = array<i64: 128, 1>}> : (memref<0xf32, 3>) -> memref<128x128xf32, 3>
      "nvgpu.warpgroup.mma.store"(%81, %83) : (!nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>, memref<128x128xf32, 3>) -> ()
      %84 = "arith.divui"(%74, %64) : (index, index) -> index
      %85 = "arith.remui"(%74, %64) : (index, index) -> index
      "scf.for"(%84, %63, %56) ({
      ^bb0(%arg21: index):
        %86 = "arith.muli"(%85, %56) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        %87 = "vector.load"(%83, %arg21, %86) : (memref<128x128xf32, 3>, index, index) -> vector<4xf32>
        "vector.store"(%87, %48, %arg21, %86) : (vector<4xf32>, memref<128x128xf32>, index, index) -> ()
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
        accept nvgpu_dialect_cover_1 {
            input: r#"func.func @ldmatrix(%arg0: memref<?x?xf16, 3>, %x: index, %y: index) {
  %l = nvgpu.ldmatrix %arg0[%x, %y] {numTiles = 4 : i32, transpose = false} :
    memref<?x?xf16, 3> -> vector<4x2xf16>
  return
}

func.func @mma_sync(%arg0: vector<4x2xf16>,
               %arg1: vector<2x2xf16>,
               %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync(%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} :
    (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}

func.func @mma_sp_sync_f16_16832(%arg0: vector<4x2xf16>,
                                 %arg1: vector<4x2xf16>,
                                 %arg2: vector<2x2xf16>,
                                 %arg3: vector<2xi16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 32]} :
    (vector<4x2xf16>, vector<4x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}

func.func @mma_sp_sync_f16_16816(%arg0: vector<2x2xf16>,
                                 %arg1: vector<2x2xf16>,
                                 %arg2: vector<2x2xf16>,
                                 %arg3: vector<2xi16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 16]} :
    (vector<2x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}

func.func @mma_sp_sync_i8_16864(%arg0: vector<4x4xi8>,
                                %arg1: vector<4x4xi8>,
                                %arg2: vector<2x2xi32>,
                                %arg3: vector<2xi16>) -> vector<2x2xi32> {
  %d = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 64]} :
    (vector<4x4xi8>, vector<4x4xi8>, vector<2x2xi32>) -> vector<2x2xi32>
  return %d : vector<2x2xi32>
}

func.func @async_cp(%dst : memref<2x7x5xf32, 3>, %src : memref<4x5xf32>){
  %c0 = arith.constant 0 : index
  %0 = nvgpu.device_async_copy %src[%c0, %c0], %dst[%c0, %c0, %c0], 4 : memref<4x5xf32> to memref<2x7x5xf32, 3>
  %token = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %token {numGroups = 1 : i32}
  return
}

func.func @warpgroup_mma_init_accumulator() {
  %acc = nvgpu.warpgroup.mma.init.accumulator
      -> !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
  return
}

func.func @warpgroup_mma_store(
    %acc: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>,
    %dst: memref<64x128xf32, 3>) {
  nvgpu.warpgroup.mma.store %acc, %dst :
      !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
      to memref<64x128xf32, 3>
  return
}
"#,
            custom: r#"module {
  func.func @ldmatrix(%arg0: memref<?x?xf16, 3>, %arg1: index, %arg2: index) {
    %0 = nvgpu.ldmatrix %arg0[%arg1, %arg2] {numTiles = 4 : i32, transpose = false} : memref<?x?xf16, 3> -> vector<4x2xf16>
    return
  }
  func.func @mma_sync(%arg0: vector<4x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
    %0 = nvgpu.mma.sync(%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
    return %0 : vector<2x2xf16>
  }
  func.func @mma_sp_sync_f16_16832(%arg0: vector<4x2xf16>, %arg1: vector<4x2xf16>, %arg2: vector<2x2xf16>, %arg3: vector<2xi16>) -> vector<2x2xf16> {
    %0 = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 32]} : (vector<4x2xf16>, vector<4x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
    return %0 : vector<2x2xf16>
  }
  func.func @mma_sp_sync_f16_16816(%arg0: vector<2x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>, %arg3: vector<2xi16>) -> vector<2x2xf16> {
    %0 = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 16]} : (vector<2x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
    return %0 : vector<2x2xf16>
  }
  func.func @mma_sp_sync_i8_16864(%arg0: vector<4x4xi8>, %arg1: vector<4x4xi8>, %arg2: vector<2x2xi32>, %arg3: vector<2xi16>) -> vector<2x2xi32> {
    %0 = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 64]} : (vector<4x4xi8>, vector<4x4xi8>, vector<2x2xi32>) -> vector<2x2xi32>
    return %0 : vector<2x2xi32>
  }
  func.func @async_cp(%arg0: memref<2x7x5xf32, 3>, %arg1: memref<4x5xf32>) {
    %c0 = arith.constant 0 : index
    %0 = nvgpu.device_async_copy %arg1[%c0, %c0], %arg0[%c0, %c0, %c0], 4 : memref<4x5xf32> to memref<2x7x5xf32, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    return
  }
  func.func @warpgroup_mma_init_accumulator() {
    %0 = nvgpu.warpgroup.mma.init.accumulator -> <fragmented = vector<64x128xf32>>
    return
  }
  func.func @warpgroup_mma_store(%arg0: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, %arg1: memref<64x128xf32, 3>) {
    nvgpu.warpgroup.mma.store %arg0, %arg1 : <fragmented = vector<64x128xf32>> to memref<64x128xf32, 3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf16, 3>, index, index) -> (), sym_name = "ldmatrix"}> ({
  ^bb0(%arg19: memref<?x?xf16, 3>, %arg20: index, %arg21: index):
    %8 = "nvgpu.ldmatrix"(%arg19, %arg20, %arg21) <{numTiles = 4 : i32, transpose = false}> : (memref<?x?xf16, 3>, index, index) -> vector<4x2xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>, sym_name = "mma_sync"}> ({
  ^bb0(%arg16: vector<4x2xf16>, %arg17: vector<2x2xf16>, %arg18: vector<2x2xf16>):
    %7 = "nvgpu.mma.sync"(%arg16, %arg17, %arg18) <{mmaShape = [16, 8, 16]}> : (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
    "func.return"(%7) : (vector<2x2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x2xf16>, vector<4x2xf16>, vector<2x2xf16>, vector<2xi16>) -> vector<2x2xf16>, sym_name = "mma_sp_sync_f16_16832"}> ({
  ^bb0(%arg12: vector<4x2xf16>, %arg13: vector<4x2xf16>, %arg14: vector<2x2xf16>, %arg15: vector<2xi16>):
    %6 = "nvgpu.mma.sp.sync"(%arg12, %arg13, %arg14, %arg15) <{mmaShape = [16, 8, 32], sparsitySelector = 0 : i32}> : (vector<4x2xf16>, vector<4x2xf16>, vector<2x2xf16>, vector<2xi16>) -> vector<2x2xf16>
    "func.return"(%6) : (vector<2x2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2x2xf16>, vector<2x2xf16>, vector<2x2xf16>, vector<2xi16>) -> vector<2x2xf16>, sym_name = "mma_sp_sync_f16_16816"}> ({
  ^bb0(%arg8: vector<2x2xf16>, %arg9: vector<2x2xf16>, %arg10: vector<2x2xf16>, %arg11: vector<2xi16>):
    %5 = "nvgpu.mma.sp.sync"(%arg8, %arg9, %arg10, %arg11) <{mmaShape = [16, 8, 16], sparsitySelector = 0 : i32}> : (vector<2x2xf16>, vector<2x2xf16>, vector<2x2xf16>, vector<2xi16>) -> vector<2x2xf16>
    "func.return"(%5) : (vector<2x2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x4xi8>, vector<4x4xi8>, vector<2x2xi32>, vector<2xi16>) -> vector<2x2xi32>, sym_name = "mma_sp_sync_i8_16864"}> ({
  ^bb0(%arg4: vector<4x4xi8>, %arg5: vector<4x4xi8>, %arg6: vector<2x2xi32>, %arg7: vector<2xi16>):
    %4 = "nvgpu.mma.sp.sync"(%arg4, %arg5, %arg6, %arg7) <{mmaShape = [16, 8, 64], sparsitySelector = 0 : i32}> : (vector<4x4xi8>, vector<4x4xi8>, vector<2x2xi32>, vector<2xi16>) -> vector<2x2xi32>
    "func.return"(%4) : (vector<2x2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<2x7x5xf32, 3>, memref<4x5xf32>) -> (), sym_name = "async_cp"}> ({
  ^bb0(%arg2: memref<2x7x5xf32, 3>, %arg3: memref<4x5xf32>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "nvgpu.device_async_copy"(%arg2, %1, %1, %1, %arg3, %1, %1) <{dstElements = 4 : index, operandSegmentSizes = array<i32: 1, 3, 1, 2, 0>}> : (memref<2x7x5xf32, 3>, index, index, index, memref<4x5xf32>, index, index) -> !nvgpu.device.async.token
    %3 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "warpgroup_mma_init_accumulator"}> ({
    %0 = "nvgpu.warpgroup.mma.init.accumulator"() : () -> !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, memref<64x128xf32, 3>) -> (), sym_name = "warpgroup_mma_store"}> ({
  ^bb0(%arg0: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, %arg1: memref<64x128xf32, 3>):
    "nvgpu.warpgroup.mma.store"(%arg0, %arg1) : (!nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>, memref<64x128xf32, 3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvgpu_dialect_cover_2 {
            input: r#"func.func @cvt_float_e5m2_to_f16(%in : vector<8xf8E5M2>) {
  %out = nvgpu.extf %in : vector<8xf8E5M2> to vector<8xf16>
  return 
}
"#,
            custom: r#"module {
  func.func @cvt_float_e5m2_to_f16(%arg0: vector<8xf8E5M2>) {
    %0 = nvgpu.extf %arg0 : vector<8xf8E5M2> to vector<8xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf8E5M2>) -> (), sym_name = "cvt_float_e5m2_to_f16"}> ({
  ^bb0(%arg0: vector<8xf8E5M2>):
    %0 = "nvgpu.extf"(%arg0) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>}> : (vector<8xf8E5M2>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvgpu_dialect_cover_3 {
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
        accept nvgpu_dialect_cover_4 {
            input: r#"// Large-vector smoke tests for nvgpu.truncf.

func.func @cvt_large_f32_to_f16(%in : vector<400xf32>) -> vector<400xf16> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf16>
  return %out : vector<400xf16>
}

func.func @cvt_large_f32_to_bf16(%in : vector<400xf32>) -> vector<400xbf16> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xbf16>
  return %out : vector<400xbf16>
}

func.func @cvt_large_f32_to_f8(%in : vector<400xf32>) -> vector<400xf8E4M3FN> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf8E4M3FN>
  return %out : vector<400xf8E4M3FN>
}

func.func @cvt_large_f32_to_f6(%in : vector<400xf32>) -> vector<400xf6E2M3FN> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf6E2M3FN>
  return %out : vector<400xf6E2M3FN>
}

func.func @cvt_large_f32_to_f4(%in : vector<400xf32>) -> vector<400xf4E2M1FN> {
  %out = nvgpu.truncf %in : vector<400xf32> to vector<400xf4E2M1FN>
  return %out : vector<400xf4E2M1FN>
}

func.func @cvt_large_f16_to_f8(%in : vector<400xf16>) -> vector<400xf8E4M3FN> {
  %out = nvgpu.truncf %in : vector<400xf16> to vector<400xf8E4M3FN>
  return %out : vector<400xf8E4M3FN>
}

func.func @cvt_large_bf16_to_f6(%in : vector<400xbf16>) -> vector<400xf6E3M2FN> {
  %out = nvgpu.truncf %in : vector<400xbf16> to vector<400xf6E3M2FN>
  return %out : vector<400xf6E3M2FN>
}
"#,
            custom: r#"module {
  func.func @cvt_large_f32_to_f16(%arg0: vector<400xf32>) -> vector<400xf16> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf16>
    return %0 : vector<400xf16>
  }
  func.func @cvt_large_f32_to_bf16(%arg0: vector<400xf32>) -> vector<400xbf16> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xbf16>
    return %0 : vector<400xbf16>
  }
  func.func @cvt_large_f32_to_f8(%arg0: vector<400xf32>) -> vector<400xf8E4M3FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf8E4M3FN>
    return %0 : vector<400xf8E4M3FN>
  }
  func.func @cvt_large_f32_to_f6(%arg0: vector<400xf32>) -> vector<400xf6E2M3FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf6E2M3FN>
    return %0 : vector<400xf6E2M3FN>
  }
  func.func @cvt_large_f32_to_f4(%arg0: vector<400xf32>) -> vector<400xf4E2M1FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf32> to vector<400xf4E2M1FN>
    return %0 : vector<400xf4E2M1FN>
  }
  func.func @cvt_large_f16_to_f8(%arg0: vector<400xf16>) -> vector<400xf8E4M3FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xf16> to vector<400xf8E4M3FN>
    return %0 : vector<400xf8E4M3FN>
  }
  func.func @cvt_large_bf16_to_f6(%arg0: vector<400xbf16>) -> vector<400xf6E3M2FN> {
    %0 = nvgpu.truncf %arg0 : vector<400xbf16> to vector<400xf6E3M2FN>
    return %0 : vector<400xf6E3M2FN>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf16>, sym_name = "cvt_large_f32_to_f16"}> ({
  ^bb0(%arg6: vector<400xf32>):
    %6 = "nvgpu.truncf"(%arg6) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf16>
    "func.return"(%6) : (vector<400xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xbf16>, sym_name = "cvt_large_f32_to_bf16"}> ({
  ^bb0(%arg5: vector<400xf32>):
    %5 = "nvgpu.truncf"(%arg5) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xbf16>
    "func.return"(%5) : (vector<400xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf8E4M3FN>, sym_name = "cvt_large_f32_to_f8"}> ({
  ^bb0(%arg4: vector<400xf32>):
    %4 = "nvgpu.truncf"(%arg4) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf8E4M3FN>
    "func.return"(%4) : (vector<400xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf6E2M3FN>, sym_name = "cvt_large_f32_to_f6"}> ({
  ^bb0(%arg3: vector<400xf32>):
    %3 = "nvgpu.truncf"(%arg3) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf6E2M3FN>
    "func.return"(%3) : (vector<400xf6E2M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf32>) -> vector<400xf4E2M1FN>, sym_name = "cvt_large_f32_to_f4"}> ({
  ^bb0(%arg2: vector<400xf32>):
    %2 = "nvgpu.truncf"(%arg2) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf32>) -> vector<400xf4E2M1FN>
    "func.return"(%2) : (vector<400xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xf16>) -> vector<400xf8E4M3FN>, sym_name = "cvt_large_f16_to_f8"}> ({
  ^bb0(%arg1: vector<400xf16>):
    %1 = "nvgpu.truncf"(%arg1) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xf16>) -> vector<400xf8E4M3FN>
    "func.return"(%1) : (vector<400xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<400xbf16>) -> vector<400xf6E3M2FN>, sym_name = "cvt_large_bf16_to_f6"}> ({
  ^bb0(%arg0: vector<400xbf16>):
    %0 = "nvgpu.truncf"(%arg0) <{relu = false, rnd = #nvvm.fp_rnd_mode<rn>, sat = #nvvm.sat_mode<satfinite>}> : (vector<400xbf16>) -> vector<400xf6E3M2FN>
    "func.return"(%0) : (vector<400xf6E3M2FN>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept nvgpu_dialect_cover_5 {
            input: r#"!barrierType = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tokenType = !nvgpu.mbarrier.token
!tensorMap1d = !nvgpu.tensormap.descriptor<tensor = memref<128xf32,3>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!tensorMap2d = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>,       swizzle=swizzle_32b, l2promo = none,        oob = zero, interleave = none>
!tensorMap3d = !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32,3>,     swizzle=swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>
!tensorMap4d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32,3>,   swizzle=swizzle_128b,l2promo = l2promo_128b,oob = zero, interleave = none>
!tensorMap5d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32,3>, swizzle=none,        l2promo = none,        oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tensorMap1dgpuspace = !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!lhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!rhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, strided<[64, 1], offset: 8192>, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!tensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16,3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>

func.func @mbarrier_nocomplete() {
  %num_threads = arith.constant 128 : index
  %count = arith.constant 12 : index
  %c0 = arith.constant 0 : index

  %barrier = nvgpu.mbarrier.create -> !barrierType

  nvgpu.mbarrier.init %barrier[%c0], %num_threads : !barrierType

  %token = nvgpu.mbarrier.arrive.nocomplete %barrier[%c0], %count : !barrierType -> !tokenType

  %isDone = nvgpu.mbarrier.test.wait %barrier[%c0], %token : !barrierType, !tokenType

  func.return
}

func.func @mbarrier() {
  %num_threads = arith.constant 128 : index
  %c0 = arith.constant 0 : index

  %barrier = nvgpu.mbarrier.create -> !barrierType

    nvgpu.mbarrier.init %barrier[%c0], %num_threads : !barrierType

  %token = nvgpu.mbarrier.arrive %barrier[%c0] : !barrierType -> !tokenType

  %isDone = nvgpu.mbarrier.test.wait %barrier[%c0], %token : !barrierType, !tokenType

  func.return
}

func.func @tma_fence(%tensorMap1d: !tensorMap1d) {
  nvgpu.tma.fence.descriptor %tensorMap1d: !tensorMap1d
  func.return
}

func.func @rcp_approx_ftz_f32(%in: vector<32x16xf32>) {
  %out = nvgpu.rcp %in {approx = true, ftz = true} : vector<32x16xf32>
  return
}

func.func @mbarrier_get(%barriers : !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5>) {
  %c2 = arith.constant 2 : index
  nvgpu.mbarrier.get %barriers[%c2] : !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5> -> i32

  %c4 = arith.constant 4 : index
  nvgpu.mbarrier.get %barriers[%c4] : !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5> -> i64
  func.return
}
"#,
            custom: r#"module {
  func.func @mbarrier_nocomplete() {
    %c128 = arith.constant 128 : index
    %c12 = arith.constant 12 : index
    %c0 = arith.constant 0 : index
    %0 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>>
    nvgpu.mbarrier.init %0[%c0], %c128 : <memorySpace = #gpu.address_space<workgroup>>
    %1 = nvgpu.mbarrier.arrive.nocomplete %0[%c0], %c12 : <memorySpace = #gpu.address_space<workgroup>> -> !nvgpu.mbarrier.token
    %2 = nvgpu.mbarrier.test.wait %0[%c0], %1 : <memorySpace = #gpu.address_space<workgroup>>, !nvgpu.mbarrier.token
    return
  }
  func.func @mbarrier() {
    %c128 = arith.constant 128 : index
    %c0 = arith.constant 0 : index
    %0 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>>
    nvgpu.mbarrier.init %0[%c0], %c128 : <memorySpace = #gpu.address_space<workgroup>>
    %1 = nvgpu.mbarrier.arrive %0[%c0] : <memorySpace = #gpu.address_space<workgroup>> -> !nvgpu.mbarrier.token
    %2 = nvgpu.mbarrier.test.wait %0[%c0], %1 : <memorySpace = #gpu.address_space<workgroup>>, !nvgpu.mbarrier.token
    return
  }
  func.func @tma_fence(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>) {
    nvgpu.tma.fence.descriptor %arg0 : <tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>
    return
  }
  func.func @rcp_approx_ftz_f32(%arg0: vector<32x16xf32>) {
    %0 = nvgpu.rcp %arg0 {approx = true, ftz = true} : vector<32x16xf32>
    return
  }
  func.func @mbarrier_get(%arg0: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5>) {
    %c2 = arith.constant 2 : index
    %0 = nvgpu.mbarrier.get %arg0[%c2] : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 5> -> i32
    %c4 = arith.constant 4 : index
    %1 = nvgpu.mbarrier.get %arg0[%c4] : <memorySpace = #gpu.address_space<workgroup>, num_barriers = 5> -> i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "mbarrier_nocomplete"}> ({
    %10 = "arith.constant"() <{value = 128 : index}> : () -> index
    %11 = "arith.constant"() <{value = 12 : index}> : () -> index
    %12 = "arith.constant"() <{value = 0 : index}> : () -> index
    %13 = "nvgpu.mbarrier.create"() : () -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
    "nvgpu.mbarrier.init"(%13, %10, %12) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> ()
    %14 = "nvgpu.mbarrier.arrive.nocomplete"(%13, %12, %11) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> !nvgpu.mbarrier.token
    %15 = "nvgpu.mbarrier.test.wait"(%13, %14, %12) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.mbarrier.token, index) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "mbarrier"}> ({
    %5 = "arith.constant"() <{value = 128 : index}> : () -> index
    %6 = "arith.constant"() <{value = 0 : index}> : () -> index
    %7 = "nvgpu.mbarrier.create"() : () -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
    "nvgpu.mbarrier.init"(%7, %5, %6) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> ()
    %8 = "nvgpu.mbarrier.arrive"(%7, %6) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index) -> !nvgpu.mbarrier.token
    %9 = "nvgpu.mbarrier.test.wait"(%7, %8, %6) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.mbarrier.token, index) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>) -> (), sym_name = "tma_fence"}> ({
  ^bb0(%arg2: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>):
    "nvgpu.tma.fence.descriptor"(%arg2) : (!nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<32x16xf32>) -> (), sym_name = "rcp_approx_ftz_f32"}> ({
  ^bb0(%arg1: vector<32x16xf32>):
    %4 = "nvgpu.rcp"(%arg1) <{approx = true, ftz = true, rounding = #nvvm.fp_rnd_mode<none>}> : (vector<32x16xf32>) -> vector<32x16xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5>) -> (), sym_name = "mbarrier_get"}> ({
  ^bb0(%arg0: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5>):
    %0 = "arith.constant"() <{value = 2 : index}> : () -> index
    %1 = "nvgpu.mbarrier.get"(%arg0, %0) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5>, index) -> i32
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    %3 = "nvgpu.mbarrier.get"(%arg0, %2) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>, num_barriers = 5>, index) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
