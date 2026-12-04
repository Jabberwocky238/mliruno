//! The `amdgpu` dialect, as upstream's `AMDGPU.td` define it.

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
pub(crate) use _verify::Amdgpu as Rules;
mod dot;
pub use dot::*;
mod dpp;
pub use dpp::*;
mod ds_async_barrier_arrive;
pub use ds_async_barrier_arrive::*;
mod ds_barrier_arrive;
pub use ds_barrier_arrive::*;
mod ds_barrier_init;
pub use ds_barrier_init::*;
mod ds_barrier_poll_state;
pub use ds_barrier_poll_state::*;
mod ds_barrier_state_init_count;
pub use ds_barrier_state_init_count::*;
mod ds_barrier_state_pending_count;
pub use ds_barrier_state_pending_count::*;
mod ds_barrier_state_phase;
pub use ds_barrier_state_phase::*;
mod ds_barrier_state_phase_parity;
pub use ds_barrier_state_phase_parity::*;
mod ext_packed_fp8;
pub use ext_packed_fp8::*;
mod fat_raw_buffer_cast;
pub use fat_raw_buffer_cast::*;
mod gather_to_lds;
pub use gather_to_lds::*;
mod global_load_async_to_lds;
pub use global_load_async_to_lds::*;
mod global_prefetch;
pub use global_prefetch::*;
mod global_transpose_load;
pub use global_transpose_load::*;
mod lds_barrier;
pub use lds_barrier::*;
mod make_dma_base;
pub use make_dma_base::*;
mod make_dma_descriptor;
pub use make_dma_descriptor::*;
mod make_gather_dma_base;
pub use make_gather_dma_base::*;
mod make_gather_dma_descriptor;
pub use make_gather_dma_descriptor::*;
mod memory_counter_wait;
pub use memory_counter_wait::*;
mod mfma;
pub use mfma::*;
mod packed_scaled_trunc;
pub use packed_scaled_trunc::*;
mod packed_stoch_round_fp8;
pub use packed_stoch_round_fp8::*;
mod packed_trunc_2xfp8;
pub use packed_trunc_2xfp8::*;
mod permlane_swap;
pub use permlane_swap::*;
mod permlane_var;
pub use permlane_var::*;
mod raw_buffer_atomic_cmpswap;
pub use raw_buffer_atomic_cmpswap::*;
mod raw_buffer_atomic_fadd;
pub use raw_buffer_atomic_fadd::*;
mod raw_buffer_atomic_fmax;
pub use raw_buffer_atomic_fmax::*;
mod raw_buffer_atomic_smax;
pub use raw_buffer_atomic_smax::*;
mod raw_buffer_atomic_umin;
pub use raw_buffer_atomic_umin::*;
mod raw_buffer_load;
pub use raw_buffer_load::*;
mod raw_buffer_store;
pub use raw_buffer_store::*;
mod scaled_ext_packed;
pub use scaled_ext_packed::*;
mod scaled_ext_packed_matrix;
pub use scaled_ext_packed_matrix::*;
mod scaled_mfma;
pub use scaled_mfma::*;
mod scaled_wmma;
pub use scaled_wmma::*;
mod sched_barrier;
pub use sched_barrier::*;
mod sparse_mfma;
pub use sparse_mfma::*;
mod sparse_wmma;
pub use sparse_wmma::*;
mod swizzle_bitmode;
pub use swizzle_bitmode::*;
mod tensor_load_to_lds;
pub use tensor_load_to_lds::*;
mod tensor_store_from_lds;
pub use tensor_store_from_lds::*;
mod transpose_load;
pub use transpose_load::*;
mod wmma;
pub use wmma::*;

/// The `amdgpu` dialect.
#[mlircontext::dialect(
    "amdgpu",
    ops = [
        DPPOp<'a>,
        DotOp<'a>,
        DsAsyncBarrierArriveOp<'a>,
        DsBarrierArriveOp<'a>,
        DsBarrierInitOp<'a>,
        DsBarrierPollStateOp<'a>,
        DsBarrierStateInitCountOp<'a>,
        DsBarrierStatePendingCountOp<'a>,
        DsBarrierStatePhaseOp<'a>,
        DsBarrierStatePhaseParity<'a>,
        ExtPackedFp8Op<'a>,
        FatRawBufferCastOp<'a>,
        GatherToLDSOp<'a>,
        GlobalLoadAsyncToLDSOp<'a>,
        GlobalPrefetchOp<'a>,
        GlobalTransposeLoadOp<'a>,
        LDSBarrierOp<'a>,
        MFMAOp<'a>,
        MakeDmaBaseOp<'a>,
        MakeDmaDescriptorOp<'a>,
        MakeGatherDmaBaseOp<'a>,
        MakeGatherDmaDescriptorOp<'a>,
        MemoryCounterWaitOp<'a>,
        PackedScaledTruncOp<'a>,
        PackedStochRoundFp8Op<'a>,
        PackedTrunc2xFp8Op<'a>,
        PermlaneSwapOp<'a>,
        PermlaneVarOp<'a>,
        RawBufferAtomicCmpswapOp<'a>,
        RawBufferAtomicFaddOp<'a>,
        RawBufferAtomicFmaxOp<'a>,
        RawBufferAtomicSmaxOp<'a>,
        RawBufferAtomicUminOp<'a>,
        RawBufferLoadOp<'a>,
        RawBufferStoreOp<'a>,
        ScaledExtPackedMatrixOp<'a>,
        ScaledExtPackedOp<'a>,
        ScaledMFMAOp<'a>,
        ScaledWMMAOp<'a>,
        SchedBarrierOp<'a>,
        SparseMFMAOp<'a>,
        SparseWMMAOp<'a>,
        SwizzleBitModeOp<'a>,
        TensorLoadToLDSOp<'a>,
        TensorStoreFromLDSOp<'a>,
        TransposeLoadOp<'a>,
        WMMAOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum AmdgpuDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept amdgpu_combined_0 {
            input: r#"#gpu_wg = #gpu.address_space<workgroup>

func.func @test_ds_barrier_ops_expand_shape(%barrier: memref<16x!amdgpu.ds_barrier_state, #gpu_wg>, %i: index, %j: index, %participants: i32, %count: i64) -> !amdgpu.ds_barrier_state {

  %expand_barrier = memref.expand_shape %barrier [[0, 1]] output_shape [4, 4]
    : memref<16x!amdgpu.ds_barrier_state, #gpu_wg>
    into memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>
  amdgpu.ds_barrier_init %expand_barrier[%i, %j], %participants
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>, i32
  %state = amdgpu.ds_barrier_poll_state %expand_barrier[%i, %j]
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg> -> !amdgpu.ds_barrier_state
  amdgpu.ds_async_barrier_arrive %expand_barrier[%i, %j]
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>
  %old_state = amdgpu.ds_barrier_arrive %expand_barrier[%i, %j], %count
    : memref<4x4x!amdgpu.ds_barrier_state, #gpu_wg>, i64 -> !amdgpu.ds_barrier_state
  return %old_state : !amdgpu.ds_barrier_state
}
"#,
            custom: r#"module {
  func.func @test_ds_barrier_ops_expand_shape(%arg0: memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg1: index, %arg2: index, %arg3: i32, %arg4: i64) -> !amdgpu.ds_barrier_state {
    %expand_shape = memref.expand_shape %arg0 [[0, 1]] output_shape [4, 4] : memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> into memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    amdgpu.ds_barrier_init %expand_shape[%arg1, %arg2], %arg3 : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32
    %0 = amdgpu.ds_barrier_poll_state %expand_shape[%arg1, %arg2] : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> -> !amdgpu.ds_barrier_state
    amdgpu.ds_async_barrier_arrive %expand_shape[%arg1, %arg2] : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    %1 = amdgpu.ds_barrier_arrive %expand_shape[%arg1, %arg2], %arg4 : memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64 -> !amdgpu.ds_barrier_state
    return %1 : !amdgpu.ds_barrier_state
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index, i32, i64) -> !amdgpu.ds_barrier_state, sym_name = "test_ds_barrier_ops_expand_shape"}> ({
  ^bb0(%arg0: memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg1: index, %arg2: index, %arg3: i32, %arg4: i64):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0, 1]], static_output_shape = array<i64: 4, 4>}> : (memref<16x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    "amdgpu.ds_barrier_init"(%0, %arg1, %arg2, %arg3) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index, i32) -> ()
    %1 = "amdgpu.ds_barrier_poll_state"(%0, %arg1, %arg2) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.ds_barrier_state
    "amdgpu.ds_async_barrier_arrive"(%0, %arg1, %arg2) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index) -> ()
    %2 = "amdgpu.ds_barrier_arrive"(%0, %arg1, %arg2, %arg4) : (memref<4x4x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, index, index, i64) -> !amdgpu.ds_barrier_state
    "func.return"(%2) : (!amdgpu.ds_barrier_state) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_0 {
            input: r#"func.func @make_dma_descriptor_workgroup_mask(%base: !amdgpu.tdm_base<i32>, %wg_mask: vector<16xi1>, %timeout: i1) -> !amdgpu.tdm_descriptor {














  %descriptor = amdgpu.make_dma_descriptor %base globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] workgroupMask %wg_mask earlyTimeout %timeout : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}

func.func @tensor_load_to_lds(%desc: !amdgpu.tdm_descriptor) {
  amdgpu.tensor_load_to_lds %desc : !amdgpu.tdm_descriptor
  func.return
}

func.func @tensor_store_from_lds(%desc: !amdgpu.tdm_descriptor) {
  amdgpu.tensor_store_from_lds %desc : !amdgpu.tdm_descriptor
  func.return
}

func.func @make_gather_dma_descriptor(%base: !amdgpu.tdm_gather_base<i32, i16>, %indices: vector<13xi16>) -> !amdgpu.tdm_descriptor {


















  %descriptor = amdgpu.make_gather_dma_descriptor %base[%indices] globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] : !amdgpu.tdm_gather_base<i32, i16>, vector<13xi16> -> !amdgpu.tdm_descriptor
  func.return %descriptor : !amdgpu.tdm_descriptor
}

/// LDS barriers

func.func @ds_barrier_init(%barrier: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %participants: i32) {
  amdgpu.ds_barrier_init %barrier[], %participants : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32
  func.return
}

func.func @ds_barrier_poll_state(%barrier: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> !amdgpu.ds_barrier_state {
  %state = amdgpu.ds_barrier_poll_state %barrier[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> -> !amdgpu.ds_barrier_state
  func.return %state : !amdgpu.ds_barrier_state
}

func.func @ds_async_barrier_arrive(%barrier: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) {
  amdgpu.ds_async_barrier_arrive %barrier[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
  func.return
}

func.func @ds_barrier_arrive(%barrier: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %count: i64) -> !amdgpu.ds_barrier_state {
  %old_state = amdgpu.ds_barrier_arrive %barrier[], %count : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64 -> !amdgpu.ds_barrier_state
  func.return %old_state : !amdgpu.ds_barrier_state
}

func.func @ds_barrier_state_phase(%state: !amdgpu.ds_barrier_state) -> i32 {
  %phase = amdgpu.ds_barrier_state_phase %state : !amdgpu.ds_barrier_state -> i32
  func.return %phase : i32
}

func.func @ds_barrier_state_pending_count(%state: !amdgpu.ds_barrier_state) -> i32 {
  %pending = amdgpu.ds_barrier_state_pending_count %state : !amdgpu.ds_barrier_state -> i32
  func.return %pending : i32
}

func.func @ds_barrier_state_init_count(%state: !amdgpu.ds_barrier_state) -> i32 {
  %init = amdgpu.ds_barrier_state_init_count %state : !amdgpu.ds_barrier_state -> i32
  func.return %init : i32
}

func.func @ds_barrier_state_phase_parity(%state: !amdgpu.ds_barrier_state) -> i1 {
  %parity = amdgpu.ds_barrier_state_phase_parity %state : !amdgpu.ds_barrier_state -> i1
  func.return %parity : i1
}
"#,
            custom: r#"module {
  func.func @make_dma_descriptor_workgroup_mask(%arg0: !amdgpu.tdm_base<i32>, %arg1: vector<16xi1>, %arg2: i1) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_dma_descriptor %arg0 globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] workgroupMask %arg1 earlyTimeout %arg2 : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
  func.func @tensor_load_to_lds(%arg0: !amdgpu.tdm_descriptor) {
    amdgpu.tensor_load_to_lds %arg0 : !amdgpu.tdm_descriptor
    return
  }
  func.func @tensor_store_from_lds(%arg0: !amdgpu.tdm_descriptor) {
    amdgpu.tensor_store_from_lds %arg0 : !amdgpu.tdm_descriptor
    return
  }
  func.func @make_gather_dma_descriptor(%arg0: !amdgpu.tdm_gather_base<i32, i16>, %arg1: vector<13xi16>) -> !amdgpu.tdm_descriptor {
    %0 = amdgpu.make_gather_dma_descriptor %arg0[%arg1] globalSize [128, 64] globalStride [64, 1] sharedSize [128, 64] : !amdgpu.tdm_gather_base<i32, i16>, vector<13xi16> -> !amdgpu.tdm_descriptor
    return %0 : !amdgpu.tdm_descriptor
  }
  func.func @ds_barrier_init(%arg0: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg1: i32) {
    amdgpu.ds_barrier_init %arg0[], %arg1 : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32
    return
  }
  func.func @ds_barrier_poll_state(%arg0: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> !amdgpu.ds_barrier_state {
    %0 = amdgpu.ds_barrier_poll_state %arg0[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> -> !amdgpu.ds_barrier_state
    return %0 : !amdgpu.ds_barrier_state
  }
  func.func @ds_async_barrier_arrive(%arg0: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) {
    amdgpu.ds_async_barrier_arrive %arg0[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
    return
  }
  func.func @ds_barrier_arrive(%arg0: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg1: i64) -> !amdgpu.ds_barrier_state {
    %0 = amdgpu.ds_barrier_arrive %arg0[], %arg1 : memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64 -> !amdgpu.ds_barrier_state
    return %0 : !amdgpu.ds_barrier_state
  }
  func.func @ds_barrier_state_phase(%arg0: !amdgpu.ds_barrier_state) -> i32 {
    %0 = amdgpu.ds_barrier_state_phase %arg0 : !amdgpu.ds_barrier_state -> i32
    return %0 : i32
  }
  func.func @ds_barrier_state_pending_count(%arg0: !amdgpu.ds_barrier_state) -> i32 {
    %0 = amdgpu.ds_barrier_state_pending_count %arg0 : !amdgpu.ds_barrier_state -> i32
    return %0 : i32
  }
  func.func @ds_barrier_state_init_count(%arg0: !amdgpu.ds_barrier_state) -> i32 {
    %0 = amdgpu.ds_barrier_state_init_count %arg0 : !amdgpu.ds_barrier_state -> i32
    return %0 : i32
  }
  func.func @ds_barrier_state_phase_parity(%arg0: !amdgpu.ds_barrier_state) -> i1 {
    %0 = amdgpu.ds_barrier_state_phase_parity %arg0 : !amdgpu.ds_barrier_state -> i1
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!amdgpu.tdm_base<i32>, vector<16xi1>, i1) -> !amdgpu.tdm_descriptor, sym_name = "make_dma_descriptor_workgroup_mask"}> ({
  ^bb0(%arg14: !amdgpu.tdm_base<i32>, %arg15: vector<16xi1>, %arg16: i1):
    %7 = "amdgpu.make_dma_descriptor"(%arg14, %arg15, %arg16) <{global_static_sizes = array<i64: 128, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: 128, 64>}> : (!amdgpu.tdm_base<i32>, vector<16xi1>, i1) -> !amdgpu.tdm_descriptor
    "func.return"(%7) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!amdgpu.tdm_descriptor) -> (), sym_name = "tensor_load_to_lds"}> ({
  ^bb0(%arg13: !amdgpu.tdm_descriptor):
    "amdgpu.tensor_load_to_lds"(%arg13) : (!amdgpu.tdm_descriptor) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!amdgpu.tdm_descriptor) -> (), sym_name = "tensor_store_from_lds"}> ({
  ^bb0(%arg12: !amdgpu.tdm_descriptor):
    "amdgpu.tensor_store_from_lds"(%arg12) : (!amdgpu.tdm_descriptor) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!amdgpu.tdm_gather_base<i32, i16>, vector<13xi16>) -> !amdgpu.tdm_descriptor, sym_name = "make_gather_dma_descriptor"}> ({
  ^bb0(%arg10: !amdgpu.tdm_gather_base<i32, i16>, %arg11: vector<13xi16>):
    %6 = "amdgpu.make_gather_dma_descriptor"(%arg10, %arg11) <{global_static_sizes = array<i64: 128, 64>, global_static_strides = array<i64: 64, 1>, operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>, shared_static_sizes = array<i64: 128, 64>}> : (!amdgpu.tdm_gather_base<i32, i16>, vector<13xi16>) -> !amdgpu.tdm_descriptor
    "func.return"(%6) : (!amdgpu.tdm_descriptor) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32) -> (), sym_name = "ds_barrier_init"}> ({
  ^bb0(%arg8: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg9: i32):
    "amdgpu.ds_barrier_init"(%arg8, %arg9) : (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> !amdgpu.ds_barrier_state, sym_name = "ds_barrier_poll_state"}> ({
  ^bb0(%arg7: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>):
    %5 = "amdgpu.ds_barrier_poll_state"(%arg7) : (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> !amdgpu.ds_barrier_state
    "func.return"(%5) : (!amdgpu.ds_barrier_state) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> (), sym_name = "ds_async_barrier_arrive"}> ({
  ^bb0(%arg6: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>):
    "amdgpu.ds_async_barrier_arrive"(%arg6) : (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64) -> !amdgpu.ds_barrier_state, sym_name = "ds_barrier_arrive"}> ({
  ^bb0(%arg4: memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, %arg5: i64):
    %4 = "amdgpu.ds_barrier_arrive"(%arg4, %arg5) : (memref<!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64) -> !amdgpu.ds_barrier_state
    "func.return"(%4) : (!amdgpu.ds_barrier_state) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!amdgpu.ds_barrier_state) -> i32, sym_name = "ds_barrier_state_phase"}> ({
  ^bb0(%arg3: !amdgpu.ds_barrier_state):
    %3 = "amdgpu.ds_barrier_state_phase"(%arg3) : (!amdgpu.ds_barrier_state) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!amdgpu.ds_barrier_state) -> i32, sym_name = "ds_barrier_state_pending_count"}> ({
  ^bb0(%arg2: !amdgpu.ds_barrier_state):
    %2 = "amdgpu.ds_barrier_state_pending_count"(%arg2) : (!amdgpu.ds_barrier_state) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!amdgpu.ds_barrier_state) -> i32, sym_name = "ds_barrier_state_init_count"}> ({
  ^bb0(%arg1: !amdgpu.ds_barrier_state):
    %1 = "amdgpu.ds_barrier_state_init_count"(%arg1) : (!amdgpu.ds_barrier_state) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!amdgpu.ds_barrier_state) -> i1, sym_name = "ds_barrier_state_phase_parity"}> ({
  ^bb0(%arg0: !amdgpu.ds_barrier_state):
    %0 = "amdgpu.ds_barrier_state_phase_parity"(%arg0) : (!amdgpu.ds_barrier_state) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_1 {
            input: r#"func.func @fat_raw_buffer_cast(%buf: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  %ret = amdgpu.fat_raw_buffer_cast %buf : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
}

func.func @fat_raw_buffer_cast_0d(%buf: memref<i32, #gpu.address_space<global>>) -> memref<i32, #amdgpu.address_space<fat_raw_buffer>> {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  %ret = amdgpu.fat_raw_buffer_cast %buf : memref<i32, #gpu.address_space<global>> to memref<i32, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<i32, #amdgpu.address_space<fat_raw_buffer>>
}

func.func @fat_raw_buffer_cast_dyn_size_offset(%buf: memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>> {
  %ret = amdgpu.fat_raw_buffer_cast %buf : memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>> to memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>
}

func.func @fat_raw_buffer_cast_reset_offset(%buf: memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, #amdgpu.address_space<fat_raw_buffer>> {
  %ret = amdgpu.fat_raw_buffer_cast %buf resetOffset : memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>> to memref<?xi32, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<?xi32, #amdgpu.address_space<fat_raw_buffer>>
}

func.func @fat_raw_buffer_cast_valid_bytes(%buf: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
  %cu64_max = arith.constant -1 : i64
  %ret = amdgpu.fat_raw_buffer_cast %buf validBytes(%cu64_max) : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
}

func.func @fat_raw_buffer_cast_bounds_check(%buf: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
  // GFX9:  %[[numRecords:.*]] = llvm.mlir.constant({{.*}} : i64)
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // GFX1250: %[[numRecords:.*]] = llvm.mlir.constant(35184372088831 : i64)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  // RDNA:  %[[numRecords:.*]] = llvm.mlir.constant({{.*}} : i64)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(553807872 : i32)
  %ret = amdgpu.fat_raw_buffer_cast %buf boundsCheck(false) : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
}

func.func @fat_raw_buffer_cast_cache_swizzle(%buf: memref<64x64xi32, #gpu.address_space<global>>, %stride: i14) -> memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>> {
  // GFX908: %[[stride:.*]] = llvm.mlir.constant(0 : i16) : i16
  // GFX908: %[[flags:.*]] = llvm.mlir.constant
  // GFX90A: %[[stride:.*]] = llvm.mlir.constant(0 : i16) : i16
  // GFX90A: %[[flags:.*]] = llvm.mlir.constant
  // RDNA: %[[stride:.*]] = llvm.mlir.constant(0 : i16) : i16
  // RDNA: %[[flags:.*]] = llvm.mlir.constant
  // GFX942: %[[asI16:.*]] = llvm.zext %[[stride]] : i14 to i16
  // GFX942: %[[cacheSwizzleOn:.*]] = llvm.mlir.constant(16384 : i16) : i16
  // GFX942: %[[stride:.*]] = llvm.or disjoint %[[asI16]], %[[cacheSwizzleOn]]
  // GFX942: %[[flags:.*]] = llvm.mlir.constant
  // GFX1250: %[[stride:.*]] = llvm.mlir.constant(0 : i16) : i16
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %ret = amdgpu.fat_raw_buffer_cast %buf cacheSwizzleStride(%stride) : memref<64x64xi32, #gpu.address_space<global>> to memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>>
}

func.func @gpu_gcn_raw_buffer_load_scalar_i32(%buf: memref<i32>) -> i32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[] : memref<i32> -> i32
  func.return %0 : i32
}

func.func @gpu_gcn_raw_buffer_load_i32(%buf: memref<64xi32>, %idx: i32) -> i32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xi32>, i32 -> i32
  func.return %0 : i32
}

func.func @gpu_gcn_raw_buffer_load_i32_strided(%buf: memref<16x16xi32, strided<[?, ?], offset: ?>>, %i: i32, %j: i32) -> i32 {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%i, %j] :  memref<16x16xi32, strided<[?, ?], offset: ?>>, i32, i32 -> i32
  func.return %0 : i32
}

func.func @gpu_gcn_raw_buffer_load_i32_oob_off(%buf: memref<64xi32>, %idx: i32) -> i32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(553807872 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %0 = amdgpu.raw_buffer_load {boundsCheck = false} %buf[%idx] : memref<64xi32>, i32 -> i32
  func.return %0 : i32
}

func.func @gpu_gcn_raw_buffer_load_1xi32(%buf: memref<64xi32>, %idx: i32) -> vector<1xi32> {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xi32>, i32 -> vector<1xi32>
  func.return %0 : vector<1xi32>
}

func.func @gpu_gcn_raw_buffer_load_2xi32(%buf: memref<64xi32>, %idx: i32) -> vector<2xi32> {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xi32>, i32 -> vector<2xi32>
  func.return %0 : vector<2xi32>
}

func.func @gpu_gcn_raw_buffer_load_i8(%buf: memref<64xi8>, %idx: i32) -> i8 {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xi8>, i32 -> i8
  func.return %0 : i8
}

func.func @gpu_gcn_raw_buffer_load_2xi8(%buf: memref<64xi8>, %idx: i32) -> vector<2xi8> {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xi8>, i32 -> vector<2xi8>
  func.return %0 : vector<2xi8>
}

func.func @gpu_gcn_raw_buffer_load_16xi8(%buf: memref<64xi8>, %idx: i32) -> vector<16xi8> {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xi8>, i32 -> vector<16xi8>
  func.return %0 : vector<16xi8>
}

func.func @gpu_gcn_raw_buffer_load_f8E5M2FNUZ(%buf: memref<64xf8E5M2FNUZ>, %idx: i32) -> f8E5M2FNUZ {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xf8E5M2FNUZ>, i32 -> f8E5M2FNUZ
  func.return %0 : f8E5M2FNUZ
}

func.func @gpu_gcn_raw_buffer_load_4xf8E4M3FNUZ(%buf: memref<64xf8E4M3FNUZ>, %idx: i32) -> vector<4xf8E4M3FNUZ> {
  %0 = amdgpu.raw_buffer_load {boundsCheck = true} %buf[%idx] : memref<64xf8E4M3FNUZ>, i32 -> vector<4xf8E4M3FNUZ>
  func.return %0 : vector<4xf8E4M3FNUZ>
}

// Since the lowering logic is shared with loads, only bitcasts need to be rechecked
func.func @gpu_gcn_raw_buffer_store_scalar_i32(%value: i32, %buf: memref<i32>) {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  amdgpu.raw_buffer_store {boundsCheck = true} %value -> %buf[] : i32 -> memref<i32>
  func.return
}

func.func @gpu_gcn_raw_buffer_store_i32(%value: i32, %buf: memref<64xi32>, %idx: i32) {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  amdgpu.raw_buffer_store {boundsCheck = true} %value -> %buf[%idx] : i32 -> memref<64xi32>, i32
  func.return
}

func.func @gpu_gcn_raw_buffer_store_1xf32(%value: vector<1xf32>, %buf: memref<64xf32>, %idx: i32) {
  amdgpu.raw_buffer_store {boundsCheck = true} %value -> %buf[%idx] : vector<1xf32> -> memref<64xf32>, i32
  func.return
}

func.func @gpu_gcn_raw_buffer_store_2xi8(%value: vector<2xi8>, %buf: memref<64xi8>, %idx: i32) {
  amdgpu.raw_buffer_store {boundsCheck = true} %value -> %buf[%idx] : vector<2xi8> -> memref<64xi8>, i32
  func.return
}

func.func @gpu_gcn_raw_buffer_store_16xi8(%value: vector<16xi8>, %buf: memref<64xi8>, %idx: i32) {
  amdgpu.raw_buffer_store {boundsCheck = true} %value -> %buf[%idx] : vector<16xi8> -> memref<64xi8>, i32
  func.return
}

// And more so for atomic add
func.func @gpu_gcn_raw_buffer_atomic_fadd_f32(%value: f32, %buf: memref<64xf32>, %idx: i32) -> f32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %old = amdgpu.raw_buffer_atomic_fadd {boundsCheck = true} %value -> %buf[%idx] : f32 -> memref<64xf32>, i32
  func.return %old : f32
}

func.func @gpu_gcn_raw_buffer_atomic_fadd_v2f16(%value: vector<2xf16>, %buf: memref<64xf16>, %idx: i32) -> vector<2xf16> {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %old = amdgpu.raw_buffer_atomic_fadd {boundsCheck = true} %value -> %buf[%idx] : vector<2xf16> -> memref<64xf16>, i32
  func.return %old : vector<2xf16>
}

func.func @gpu_gcn_raw_buffer_atomic_fadd_v2bf16(%value: vector<2xbf16>, %buf: memref<64xbf16>, %idx: i32) -> vector<2xbf16> {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %old = amdgpu.raw_buffer_atomic_fadd {boundsCheck = true} %value -> %buf[%idx] : vector<2xbf16> -> memref<64xbf16>, i32
  func.return %old : vector<2xbf16>
}

func.func @gpu_gcn_raw_buffer_atomic_fmax_f32(%value: f32, %buf: memref<64xf32>, %idx: i32) -> f32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %old = amdgpu.raw_buffer_atomic_fmax {boundsCheck = true} %value -> %buf[%idx] : f32 -> memref<64xf32>, i32
  func.return %old : f32
}

func.func @gpu_gcn_raw_buffer_atomic_smax_i32(%value: i32, %buf: memref<64xi32>, %idx: i32) -> i32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %old = amdgpu.raw_buffer_atomic_smax {boundsCheck = true} %value -> %buf[%idx] : i32 -> memref<64xi32>, i32
  func.return %old : i32
}

func.func @gpu_gcn_raw_buffer_atomic_umin_i32(%value: i32, %buf: memref<64xi32>, %idx: i32) -> i32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %old = amdgpu.raw_buffer_atomic_umin {boundsCheck = true} %value -> %buf[%idx] : i32 -> memref<64xi32>, i32
  func.return %old : i32
}

func.func @amdgpu_raw_buffer_atomic_cmpswap_f32(%src : f32, %cmp : f32, %buf : memref<64xf32>, %idx: i32) -> f32 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %dst = amdgpu.raw_buffer_atomic_cmpswap {boundsCheck = true} %src, %cmp -> %buf[%idx] : f32 -> memref<64xf32>, i32
  func.return %dst : f32
}

func.func @amdgpu_raw_buffer_atomic_cmpswap_i64(%src : i64, %cmp : i64, %buf : memref<64xi64>, %idx: i32) -> i64 {
  // GFX9:  %[[flags:.*]] = llvm.mlir.constant(159744 : i32)
  // RDNA:  %[[flags:.*]] = llvm.mlir.constant(822243328 : i32)
  // GFX1250: %[[flags:.*]] = llvm.mlir.constant(0 : i32)
  %dst = amdgpu.raw_buffer_atomic_cmpswap {boundsCheck = true} %src, %cmp -> %buf[%idx] : i64 -> memref<64xi64>, i32
  func.return %dst : i64
}

func.func @amdgpu_raw_buffer_atomic_cmpswap_v2f16(%src : vector<2xf16>, %cmp : vector<2xf16>, %buf : memref<64xf16>, %idx: i32) -> vector<2xf16> {
  %dst = amdgpu.raw_buffer_atomic_cmpswap {boundsCheck = true} %src, %cmp -> %buf[%idx] : vector<2xf16> -> memref<64xf16>, i32
  func.return %dst : vector<2xf16>
}

func.func @lds_barrier() {
  // GFX908: llvm.inline_asm has_side_effects asm_dialect = att
  // GFX908-SAME: ";;;WARNING: BREAKS DEBUG WATCHES\0As_barrier"
  // GFX90A-NEXT: rocdl.s.barrier
  // GFX942-NEXT: rocdl.s.barrier
  // GFX10-NEXT: rocdl.s.barrier
  // GFX11-NEXT: rocdl.s.barrier
  // GFX12-NEXT: rocdl.s.barrier.signal id = -1
  // GFX12-NEXT: rocdl.s.barrier.wait id = -1
  // GFX1250-NEXT: rocdl.s.barrier.signal id = -1
  // GFX1250-NEXT: rocdl.s.barrier.wait id = -1
  amdgpu.lds_barrier
  func.return
}

func.func @sched_barrier() {
  amdgpu.sched_barrier allow = none
  amdgpu.sched_barrier allow = non_mem_non_sideeffect
  amdgpu.sched_barrier allow = valu|all_vmem
  amdgpu.sched_barrier allow = all
  func.return
}
"#,
            custom: r#"module {
  func.func @fat_raw_buffer_cast(%arg0: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  }
  func.func @fat_raw_buffer_cast_0d(%arg0: memref<i32, #gpu.address_space<global>>) -> memref<i32, #amdgpu.address_space<fat_raw_buffer>> {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 : memref<i32, #gpu.address_space<global>> to memref<i32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<i32, #amdgpu.address_space<fat_raw_buffer>>
  }
  func.func @fat_raw_buffer_cast_dyn_size_offset(%arg0: memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>> {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 : memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>> to memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>
  }
  func.func @fat_raw_buffer_cast_reset_offset(%arg0: memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, #amdgpu.address_space<fat_raw_buffer>> {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 resetOffset : memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>> to memref<?xi32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<?xi32, #amdgpu.address_space<fat_raw_buffer>>
  }
  func.func @fat_raw_buffer_cast_valid_bytes(%arg0: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
    %c-1_i64 = arith.constant -1 : i64
    %0 = amdgpu.fat_raw_buffer_cast %arg0 validBytes(%c-1_i64) : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  }
  func.func @fat_raw_buffer_cast_bounds_check(%arg0: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 boundsCheck(false) : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  }
  func.func @fat_raw_buffer_cast_cache_swizzle(%arg0: memref<64x64xi32, #gpu.address_space<global>>, %arg1: i14) -> memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>> {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 cacheSwizzleStride(%arg1) : memref<64x64xi32, #gpu.address_space<global>> to memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>>
  }
  func.func @gpu_gcn_raw_buffer_load_scalar_i32(%arg0: memref<i32>) -> i32 {
    %0 = amdgpu.raw_buffer_load %arg0[] : memref<i32> -> i32
    return %0 : i32
  }
  func.func @gpu_gcn_raw_buffer_load_i32(%arg0: memref<64xi32>, %arg1: i32) -> i32 {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xi32>, i32 -> i32
    return %0 : i32
  }
  func.func @gpu_gcn_raw_buffer_load_i32_strided(%arg0: memref<16x16xi32, strided<[?, ?], offset: ?>>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1, %arg2] : memref<16x16xi32, strided<[?, ?], offset: ?>>, i32, i32 -> i32
    return %0 : i32
  }
  func.func @gpu_gcn_raw_buffer_load_i32_oob_off(%arg0: memref<64xi32>, %arg1: i32) -> i32 {
    %0 = amdgpu.raw_buffer_load {boundsCheck = false} %arg0[%arg1] : memref<64xi32>, i32 -> i32
    return %0 : i32
  }
  func.func @gpu_gcn_raw_buffer_load_1xi32(%arg0: memref<64xi32>, %arg1: i32) -> vector<1xi32> {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xi32>, i32 -> vector<1xi32>
    return %0 : vector<1xi32>
  }
  func.func @gpu_gcn_raw_buffer_load_2xi32(%arg0: memref<64xi32>, %arg1: i32) -> vector<2xi32> {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xi32>, i32 -> vector<2xi32>
    return %0 : vector<2xi32>
  }
  func.func @gpu_gcn_raw_buffer_load_i8(%arg0: memref<64xi8>, %arg1: i32) -> i8 {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xi8>, i32 -> i8
    return %0 : i8
  }
  func.func @gpu_gcn_raw_buffer_load_2xi8(%arg0: memref<64xi8>, %arg1: i32) -> vector<2xi8> {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xi8>, i32 -> vector<2xi8>
    return %0 : vector<2xi8>
  }
  func.func @gpu_gcn_raw_buffer_load_16xi8(%arg0: memref<64xi8>, %arg1: i32) -> vector<16xi8> {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xi8>, i32 -> vector<16xi8>
    return %0 : vector<16xi8>
  }
  func.func @gpu_gcn_raw_buffer_load_f8E5M2FNUZ(%arg0: memref<64xf8E5M2FNUZ>, %arg1: i32) -> f8E5M2FNUZ {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xf8E5M2FNUZ>, i32 -> f8E5M2FNUZ
    return %0 : f8E5M2FNUZ
  }
  func.func @gpu_gcn_raw_buffer_load_4xf8E4M3FNUZ(%arg0: memref<64xf8E4M3FNUZ>, %arg1: i32) -> vector<4xf8E4M3FNUZ> {
    %0 = amdgpu.raw_buffer_load %arg0[%arg1] : memref<64xf8E4M3FNUZ>, i32 -> vector<4xf8E4M3FNUZ>
    return %0 : vector<4xf8E4M3FNUZ>
  }
  func.func @gpu_gcn_raw_buffer_store_scalar_i32(%arg0: i32, %arg1: memref<i32>) {
    amdgpu.raw_buffer_store %arg0 -> %arg1[] : i32 -> memref<i32>
    return
  }
  func.func @gpu_gcn_raw_buffer_store_i32(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32) {
    amdgpu.raw_buffer_store %arg0 -> %arg1[%arg2] : i32 -> memref<64xi32>, i32
    return
  }
  func.func @gpu_gcn_raw_buffer_store_1xf32(%arg0: vector<1xf32>, %arg1: memref<64xf32>, %arg2: i32) {
    amdgpu.raw_buffer_store %arg0 -> %arg1[%arg2] : vector<1xf32> -> memref<64xf32>, i32
    return
  }
  func.func @gpu_gcn_raw_buffer_store_2xi8(%arg0: vector<2xi8>, %arg1: memref<64xi8>, %arg2: i32) {
    amdgpu.raw_buffer_store %arg0 -> %arg1[%arg2] : vector<2xi8> -> memref<64xi8>, i32
    return
  }
  func.func @gpu_gcn_raw_buffer_store_16xi8(%arg0: vector<16xi8>, %arg1: memref<64xi8>, %arg2: i32) {
    amdgpu.raw_buffer_store %arg0 -> %arg1[%arg2] : vector<16xi8> -> memref<64xi8>, i32
    return
  }
  func.func @gpu_gcn_raw_buffer_atomic_fadd_f32(%arg0: f32, %arg1: memref<64xf32>, %arg2: i32) -> f32 {
    %0 = amdgpu.raw_buffer_atomic_fadd %arg0 -> %arg1[%arg2] : f32 -> memref<64xf32>, i32
    return %0 : f32
  }
  func.func @gpu_gcn_raw_buffer_atomic_fadd_v2f16(%arg0: vector<2xf16>, %arg1: memref<64xf16>, %arg2: i32) -> vector<2xf16> {
    %0 = amdgpu.raw_buffer_atomic_fadd %arg0 -> %arg1[%arg2] : vector<2xf16> -> memref<64xf16>, i32
    return %0 : vector<2xf16>
  }
  func.func @gpu_gcn_raw_buffer_atomic_fadd_v2bf16(%arg0: vector<2xbf16>, %arg1: memref<64xbf16>, %arg2: i32) -> vector<2xbf16> {
    %0 = amdgpu.raw_buffer_atomic_fadd %arg0 -> %arg1[%arg2] : vector<2xbf16> -> memref<64xbf16>, i32
    return %0 : vector<2xbf16>
  }
  func.func @gpu_gcn_raw_buffer_atomic_fmax_f32(%arg0: f32, %arg1: memref<64xf32>, %arg2: i32) -> f32 {
    %0 = amdgpu.raw_buffer_atomic_fmax %arg0 -> %arg1[%arg2] : f32 -> memref<64xf32>, i32
    return %0 : f32
  }
  func.func @gpu_gcn_raw_buffer_atomic_smax_i32(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32) -> i32 {
    %0 = amdgpu.raw_buffer_atomic_smax %arg0 -> %arg1[%arg2] : i32 -> memref<64xi32>, i32
    return %0 : i32
  }
  func.func @gpu_gcn_raw_buffer_atomic_umin_i32(%arg0: i32, %arg1: memref<64xi32>, %arg2: i32) -> i32 {
    %0 = amdgpu.raw_buffer_atomic_umin %arg0 -> %arg1[%arg2] : i32 -> memref<64xi32>, i32
    return %0 : i32
  }
  func.func @amdgpu_raw_buffer_atomic_cmpswap_f32(%arg0: f32, %arg1: f32, %arg2: memref<64xf32>, %arg3: i32) -> f32 {
    %0 = amdgpu.raw_buffer_atomic_cmpswap %arg0, %arg1 -> %arg2[%arg3] : f32 -> memref<64xf32>, i32
    return %0 : f32
  }
  func.func @amdgpu_raw_buffer_atomic_cmpswap_i64(%arg0: i64, %arg1: i64, %arg2: memref<64xi64>, %arg3: i32) -> i64 {
    %0 = amdgpu.raw_buffer_atomic_cmpswap %arg0, %arg1 -> %arg2[%arg3] : i64 -> memref<64xi64>, i32
    return %0 : i64
  }
  func.func @amdgpu_raw_buffer_atomic_cmpswap_v2f16(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: memref<64xf16>, %arg3: i32) -> vector<2xf16> {
    %0 = amdgpu.raw_buffer_atomic_cmpswap %arg0, %arg1 -> %arg2[%arg3] : vector<2xf16> -> memref<64xf16>, i32
    return %0 : vector<2xf16>
  }
  func.func @lds_barrier() {
    amdgpu.lds_barrier
    return
  }
  func.func @sched_barrier() {
    amdgpu.sched_barrier allow = none
    amdgpu.sched_barrier allow = non_mem_non_sideeffect
    amdgpu.sched_barrier allow = valu|all_vmem
    amdgpu.sched_barrier allow = all
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast"}> ({
  ^bb0(%arg73: memref<8xi32, #gpu.address_space<global>>):
    %27 = "amdgpu.fat_raw_buffer_cast"(%arg73) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%27) : (memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32, #gpu.address_space<global>>) -> memref<i32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast_0d"}> ({
  ^bb0(%arg72: memref<i32, #gpu.address_space<global>>):
    %26 = "amdgpu.fat_raw_buffer_cast"(%arg72) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<i32, #gpu.address_space<global>>) -> memref<i32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%26) : (memref<i32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast_dyn_size_offset"}> ({
  ^bb0(%arg71: memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>):
    %25 = "amdgpu.fat_raw_buffer_cast"(%arg71) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%25) : (memref<?xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast_reset_offset"}> ({
  ^bb0(%arg70: memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>):
    %24 = "amdgpu.fat_raw_buffer_cast"(%arg70) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>, resetOffset}> : (memref<?xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<?xi32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%24) : (memref<?xi32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast_valid_bytes"}> ({
  ^bb0(%arg69: memref<8xi32, #gpu.address_space<global>>):
    %22 = "arith.constant"() <{value = -1 : i64}> : () -> i64
    %23 = "amdgpu.fat_raw_buffer_cast"(%arg69, %22) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<8xi32, #gpu.address_space<global>>, i64) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%23) : (memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast_bounds_check"}> ({
  ^bb0(%arg68: memref<8xi32, #gpu.address_space<global>>):
    %21 = "amdgpu.fat_raw_buffer_cast"(%arg68) <{boundsCheck = false, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%21) : (memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xi32, #gpu.address_space<global>>, i14) -> memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast_cache_swizzle"}> ({
  ^bb0(%arg66: memref<64x64xi32, #gpu.address_space<global>>, %arg67: i14):
    %20 = "amdgpu.fat_raw_buffer_cast"(%arg66, %arg67) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 1>}> : (memref<64x64xi32, #gpu.address_space<global>>, i14) -> memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%20) : (memref<64x64xi32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<i32>) -> i32, sym_name = "gpu_gcn_raw_buffer_load_scalar_i32"}> ({
  ^bb0(%arg65: memref<i32>):
    %19 = "amdgpu.raw_buffer_load"(%arg65) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<i32>) -> i32
    "func.return"(%19) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_load_i32"}> ({
  ^bb0(%arg63: memref<64xi32>, %arg64: i32):
    %18 = "amdgpu.raw_buffer_load"(%arg63, %arg64) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xi32>, i32) -> i32
    "func.return"(%18) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16x16xi32, strided<[?, ?], offset: ?>>, i32, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_load_i32_strided"}> ({
  ^bb0(%arg60: memref<16x16xi32, strided<[?, ?], offset: ?>>, %arg61: i32, %arg62: i32):
    %17 = "amdgpu.raw_buffer_load"(%arg60, %arg61, %arg62) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 2, 0>}> : (memref<16x16xi32, strided<[?, ?], offset: ?>>, i32, i32) -> i32
    "func.return"(%17) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_load_i32_oob_off"}> ({
  ^bb0(%arg58: memref<64xi32>, %arg59: i32):
    %16 = "amdgpu.raw_buffer_load"(%arg58, %arg59) <{boundsCheck = false, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xi32>, i32) -> i32
    "func.return"(%16) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xi32>, i32) -> vector<1xi32>, sym_name = "gpu_gcn_raw_buffer_load_1xi32"}> ({
  ^bb0(%arg56: memref<64xi32>, %arg57: i32):
    %15 = "amdgpu.raw_buffer_load"(%arg56, %arg57) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xi32>, i32) -> vector<1xi32>
    "func.return"(%15) : (vector<1xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xi32>, i32) -> vector<2xi32>, sym_name = "gpu_gcn_raw_buffer_load_2xi32"}> ({
  ^bb0(%arg54: memref<64xi32>, %arg55: i32):
    %14 = "amdgpu.raw_buffer_load"(%arg54, %arg55) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xi32>, i32) -> vector<2xi32>
    "func.return"(%14) : (vector<2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xi8>, i32) -> i8, sym_name = "gpu_gcn_raw_buffer_load_i8"}> ({
  ^bb0(%arg52: memref<64xi8>, %arg53: i32):
    %13 = "amdgpu.raw_buffer_load"(%arg52, %arg53) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xi8>, i32) -> i8
    "func.return"(%13) : (i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xi8>, i32) -> vector<2xi8>, sym_name = "gpu_gcn_raw_buffer_load_2xi8"}> ({
  ^bb0(%arg50: memref<64xi8>, %arg51: i32):
    %12 = "amdgpu.raw_buffer_load"(%arg50, %arg51) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xi8>, i32) -> vector<2xi8>
    "func.return"(%12) : (vector<2xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xi8>, i32) -> vector<16xi8>, sym_name = "gpu_gcn_raw_buffer_load_16xi8"}> ({
  ^bb0(%arg48: memref<64xi8>, %arg49: i32):
    %11 = "amdgpu.raw_buffer_load"(%arg48, %arg49) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xi8>, i32) -> vector<16xi8>
    "func.return"(%11) : (vector<16xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xf8E5M2FNUZ>, i32) -> f8E5M2FNUZ, sym_name = "gpu_gcn_raw_buffer_load_f8E5M2FNUZ"}> ({
  ^bb0(%arg46: memref<64xf8E5M2FNUZ>, %arg47: i32):
    %10 = "amdgpu.raw_buffer_load"(%arg46, %arg47) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xf8E5M2FNUZ>, i32) -> f8E5M2FNUZ
    "func.return"(%10) : (f8E5M2FNUZ) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64xf8E4M3FNUZ>, i32) -> vector<4xf8E4M3FNUZ>, sym_name = "gpu_gcn_raw_buffer_load_4xf8E4M3FNUZ"}> ({
  ^bb0(%arg44: memref<64xf8E4M3FNUZ>, %arg45: i32):
    %9 = "amdgpu.raw_buffer_load"(%arg44, %arg45) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<64xf8E4M3FNUZ>, i32) -> vector<4xf8E4M3FNUZ>
    "func.return"(%9) : (vector<4xf8E4M3FNUZ>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, memref<i32>) -> (), sym_name = "gpu_gcn_raw_buffer_store_scalar_i32"}> ({
  ^bb0(%arg42: i32, %arg43: memref<i32>):
    "amdgpu.raw_buffer_store"(%arg42, %arg43) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> (), sym_name = "gpu_gcn_raw_buffer_store_i32"}> ({
  ^bb0(%arg39: i32, %arg40: memref<64xi32>, %arg41: i32):
    "amdgpu.raw_buffer_store"(%arg39, %arg40, %arg41) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (i32, memref<64xi32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>, memref<64xf32>, i32) -> (), sym_name = "gpu_gcn_raw_buffer_store_1xf32"}> ({
  ^bb0(%arg36: vector<1xf32>, %arg37: memref<64xf32>, %arg38: i32):
    "amdgpu.raw_buffer_store"(%arg36, %arg37, %arg38) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (vector<1xf32>, memref<64xf32>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi8>, memref<64xi8>, i32) -> (), sym_name = "gpu_gcn_raw_buffer_store_2xi8"}> ({
  ^bb0(%arg33: vector<2xi8>, %arg34: memref<64xi8>, %arg35: i32):
    "amdgpu.raw_buffer_store"(%arg33, %arg34, %arg35) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (vector<2xi8>, memref<64xi8>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xi8>, memref<64xi8>, i32) -> (), sym_name = "gpu_gcn_raw_buffer_store_16xi8"}> ({
  ^bb0(%arg30: vector<16xi8>, %arg31: memref<64xi8>, %arg32: i32):
    "amdgpu.raw_buffer_store"(%arg30, %arg31, %arg32) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (vector<16xi8>, memref<64xi8>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, memref<64xf32>, i32) -> f32, sym_name = "gpu_gcn_raw_buffer_atomic_fadd_f32"}> ({
  ^bb0(%arg27: f32, %arg28: memref<64xf32>, %arg29: i32):
    %8 = "amdgpu.raw_buffer_atomic_fadd"(%arg27, %arg28, %arg29) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (f32, memref<64xf32>, i32) -> f32
    "func.return"(%8) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, memref<64xf16>, i32) -> vector<2xf16>, sym_name = "gpu_gcn_raw_buffer_atomic_fadd_v2f16"}> ({
  ^bb0(%arg24: vector<2xf16>, %arg25: memref<64xf16>, %arg26: i32):
    %7 = "amdgpu.raw_buffer_atomic_fadd"(%arg24, %arg25, %arg26) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (vector<2xf16>, memref<64xf16>, i32) -> vector<2xf16>
    "func.return"(%7) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, memref<64xbf16>, i32) -> vector<2xbf16>, sym_name = "gpu_gcn_raw_buffer_atomic_fadd_v2bf16"}> ({
  ^bb0(%arg21: vector<2xbf16>, %arg22: memref<64xbf16>, %arg23: i32):
    %6 = "amdgpu.raw_buffer_atomic_fadd"(%arg21, %arg22, %arg23) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (vector<2xbf16>, memref<64xbf16>, i32) -> vector<2xbf16>
    "func.return"(%6) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, memref<64xf32>, i32) -> f32, sym_name = "gpu_gcn_raw_buffer_atomic_fmax_f32"}> ({
  ^bb0(%arg18: f32, %arg19: memref<64xf32>, %arg20: i32):
    %5 = "amdgpu.raw_buffer_atomic_fmax"(%arg18, %arg19, %arg20) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (f32, memref<64xf32>, i32) -> f32
    "func.return"(%5) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_smax_i32"}> ({
  ^bb0(%arg15: i32, %arg16: memref<64xi32>, %arg17: i32):
    %4 = "amdgpu.raw_buffer_atomic_smax"(%arg15, %arg16, %arg17) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (i32, memref<64xi32>, i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, memref<64xi32>, i32) -> i32, sym_name = "gpu_gcn_raw_buffer_atomic_umin_i32"}> ({
  ^bb0(%arg12: i32, %arg13: memref<64xi32>, %arg14: i32):
    %3 = "amdgpu.raw_buffer_atomic_umin"(%arg12, %arg13, %arg14) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (i32, memref<64xi32>, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32, memref<64xf32>, i32) -> f32, sym_name = "amdgpu_raw_buffer_atomic_cmpswap_f32"}> ({
  ^bb0(%arg8: f32, %arg9: f32, %arg10: memref<64xf32>, %arg11: i32):
    %2 = "amdgpu.raw_buffer_atomic_cmpswap"(%arg8, %arg9, %arg10, %arg11) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (f32, f32, memref<64xf32>, i32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64, memref<64xi64>, i32) -> i64, sym_name = "amdgpu_raw_buffer_atomic_cmpswap_i64"}> ({
  ^bb0(%arg4: i64, %arg5: i64, %arg6: memref<64xi64>, %arg7: i32):
    %1 = "amdgpu.raw_buffer_atomic_cmpswap"(%arg4, %arg5, %arg6, %arg7) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (i64, i64, memref<64xi64>, i32) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, memref<64xf16>, i32) -> vector<2xf16>, sym_name = "amdgpu_raw_buffer_atomic_cmpswap_v2f16"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: memref<64xf16>, %arg3: i32):
    %0 = "amdgpu.raw_buffer_atomic_cmpswap"(%arg0, %arg1, %arg2, %arg3) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>}> : (vector<2xf16>, vector<2xf16>, memref<64xf16>, i32) -> vector<2xf16>
    "func.return"(%0) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "lds_barrier"}> ({
    "amdgpu.lds_barrier"() : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "sched_barrier"}> ({
    "amdgpu.sched_barrier"() <{opts = #rocdl<sched_group_mask none>}> : () -> ()
    "amdgpu.sched_barrier"() <{opts = #rocdl<sched_group_mask non_mem_non_sideeffect>}> : () -> ()
    "amdgpu.sched_barrier"() <{opts = #rocdl<sched_group_mask valu|all_vmem>}> : () -> ()
    "amdgpu.sched_barrier"() <{opts = #rocdl<sched_group_mask all>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_2 {
            input: r#"func.func @ext_scalar(%v: f8E5M2) -> f32 {
  %ret = amdgpu.ext_packed_fp8 %v[0] : f8E5M2 to f32
  func.return %ret : f32
}

func.func @ext_short_vec(%v: vector<2xf8E4M3FN>) -> f32 {
  %ret = amdgpu.ext_packed_fp8 %v[1] : vector<2xf8E4M3FN> to f32
  func.return %ret : f32
}

func.func @ext_full_vec(%v: vector<4xf8E4M3FN>) -> f32 {
  %ret = amdgpu.ext_packed_fp8 %v[3] : vector<4xf8E4M3FN> to f32
  func.return %ret : f32
}

func.func @ext_packed_2xfp8(%v: vector<2xf8E4M3FN>) -> vector<2xf32> {
  %ret = amdgpu.ext_packed_fp8 %v[0] : vector<2xf8E4M3FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @ext_packed_4xfp8(%v: vector<4xf8E4M3FN>) -> vector<2xf32> {
  %ret = amdgpu.ext_packed_fp8 %v[1] : vector<4xf8E4M3FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @packed_trunc(%v: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_trunc_2xfp8 %v, undef into undef[word 0] : f32 to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_truncx2(%v: f32, %w: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_trunc_2xfp8 %v, %w into undef[word 0] : f32 to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_truncx2_into(%v: f32, %w: f32, %existing: vector<4xf8E5M2>) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_trunc_2xfp8 %v, %w into %existing[word 1] : f32 to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_stoch_round(%v: f32, %s: i32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_stoch_round_fp8 %v + %s into undef[0] : f32 to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_stoch_round_into(%v: f32, %s: i32, %existing: vector<4xf8E5M2>) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_stoch_round_fp8 %v + %s into %existing[1] : f32 to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}
"#,
            custom: r#"module {
  func.func @ext_scalar(%arg0: f8E5M2) -> f32 {
    %0 = amdgpu.ext_packed_fp8 %arg0[0] : f8E5M2 to f32
    return %0 : f32
  }
  func.func @ext_short_vec(%arg0: vector<2xf8E4M3FN>) -> f32 {
    %0 = amdgpu.ext_packed_fp8 %arg0[1] : vector<2xf8E4M3FN> to f32
    return %0 : f32
  }
  func.func @ext_full_vec(%arg0: vector<4xf8E4M3FN>) -> f32 {
    %0 = amdgpu.ext_packed_fp8 %arg0[3] : vector<4xf8E4M3FN> to f32
    return %0 : f32
  }
  func.func @ext_packed_2xfp8(%arg0: vector<2xf8E4M3FN>) -> vector<2xf32> {
    %0 = amdgpu.ext_packed_fp8 %arg0[0] : vector<2xf8E4M3FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @ext_packed_4xfp8(%arg0: vector<4xf8E4M3FN>) -> vector<2xf32> {
    %0 = amdgpu.ext_packed_fp8 %arg0[1] : vector<4xf8E4M3FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @packed_trunc(%arg0: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_trunc_2xfp8 %arg0, undef into undef[word 0] : f32 to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_truncx2(%arg0: f32, %arg1: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_trunc_2xfp8 %arg0, %arg1 into undef[word 0] : f32 to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_truncx2_into(%arg0: f32, %arg1: f32, %arg2: vector<4xf8E5M2>) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_trunc_2xfp8 %arg0, %arg1 into %arg2[word 1] : f32 to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_stoch_round(%arg0: f32, %arg1: i32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_stoch_round_fp8 %arg0 + %arg1 into undef[0] : f32 to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_stoch_round_into(%arg0: f32, %arg1: i32, %arg2: vector<4xf8E5M2>) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_stoch_round_fp8 %arg0 + %arg1 into %arg2[1] : f32 to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f8E5M2) -> f32, sym_name = "ext_scalar"}> ({
  ^bb0(%arg15: f8E5M2):
    %9 = "amdgpu.ext_packed_fp8"(%arg15) <{index = 0 : i32}> : (f8E5M2) -> f32
    "func.return"(%9) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>) -> f32, sym_name = "ext_short_vec"}> ({
  ^bb0(%arg14: vector<2xf8E4M3FN>):
    %8 = "amdgpu.ext_packed_fp8"(%arg14) <{index = 1 : i32}> : (vector<2xf8E4M3FN>) -> f32
    "func.return"(%8) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E4M3FN>) -> f32, sym_name = "ext_full_vec"}> ({
  ^bb0(%arg13: vector<4xf8E4M3FN>):
    %7 = "amdgpu.ext_packed_fp8"(%arg13) <{index = 3 : i32}> : (vector<4xf8E4M3FN>) -> f32
    "func.return"(%7) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>) -> vector<2xf32>, sym_name = "ext_packed_2xfp8"}> ({
  ^bb0(%arg12: vector<2xf8E4M3FN>):
    %6 = "amdgpu.ext_packed_fp8"(%arg12) <{index = 0 : i32}> : (vector<2xf8E4M3FN>) -> vector<2xf32>
    "func.return"(%6) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E4M3FN>) -> vector<2xf32>, sym_name = "ext_packed_4xfp8"}> ({
  ^bb0(%arg11: vector<4xf8E4M3FN>):
    %5 = "amdgpu.ext_packed_fp8"(%arg11) <{index = 1 : i32}> : (vector<4xf8E4M3FN>) -> vector<2xf32>
    "func.return"(%5) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> vector<4xf8E4M3FN>, sym_name = "packed_trunc"}> ({
  ^bb0(%arg10: f32):
    %4 = "amdgpu.packed_trunc_2xfp8"(%arg10) <{operandSegmentSizes = array<i32: 1, 0, 0>, wordIndex = 0 : i32}> : (f32) -> vector<4xf8E4M3FN>
    "func.return"(%4) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_truncx2"}> ({
  ^bb0(%arg8: f32, %arg9: f32):
    %3 = "amdgpu.packed_trunc_2xfp8"(%arg8, %arg9) <{operandSegmentSizes = array<i32: 1, 1, 0>, wordIndex = 0 : i32}> : (f32, f32) -> vector<4xf8E4M3FN>
    "func.return"(%3) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>, sym_name = "packed_truncx2_into"}> ({
  ^bb0(%arg5: f32, %arg6: f32, %arg7: vector<4xf8E5M2>):
    %2 = "amdgpu.packed_trunc_2xfp8"(%arg5, %arg6, %arg7) <{operandSegmentSizes = array<i32: 1, 1, 1>, wordIndex = 1 : i32}> : (f32, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%2) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32) -> vector<4xf8E4M3FN>, sym_name = "packed_stoch_round"}> ({
  ^bb0(%arg3: f32, %arg4: i32):
    %1 = "amdgpu.packed_stoch_round_fp8"(%arg3, %arg4) <{storeIndex = 0 : i32}> : (f32, i32) -> vector<4xf8E4M3FN>
    "func.return"(%1) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32, vector<4xf8E5M2>) -> vector<4xf8E5M2>, sym_name = "packed_stoch_round_into"}> ({
  ^bb0(%arg0: f32, %arg1: i32, %arg2: vector<4xf8E5M2>):
    %0 = "amdgpu.packed_stoch_round_fp8"(%arg0, %arg1, %arg2) <{storeIndex = 1 : i32}> : (f32, i32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%0) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_3 {
            input: r#"func.func @scaled_ext_packed_matrix_fp4(%v: vector<8xf4E2M1FN>, %scale: vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>) {
  %ret0 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf4E2M1FN>, vector<4xf8E8M0FNU> -> vector<8xf16>

  %ret1 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf4E2M1FN>, vector<4xf8E8M0FNU> -> vector<8xbf16>

  %ret2 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf4E2M1FN>, vector<4xf8E8M0FNU> -> vector<8xf32>
  func.return %ret0, %ret1, %ret2: vector<8xf16>, vector<8xbf16>, vector<8xf32>
}

func.func @scaled_ext_packed_matrix_fp8(%v: vector<8xf8E4M3FN>, %scale: vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>) {
  %ret0 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E4M3FN>, vector<4xf8E8M0FNU> -> vector<8xf16>

  %ret1 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E4M3FN>, vector<4xf8E8M0FNU> -> vector<8xbf16>

  %ret2 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E4M3FN>, vector<4xf8E8M0FNU> -> vector<8xf32>

  func.return %ret0, %ret1, %ret2 : vector<8xf16>, vector<8xbf16>, vector<8xf32>
}

func.func @scaled_ext_packed_matrix_bf8(%v: vector<8xf8E5M2>, %scale: vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>) {
  %ret0 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xf16>

  %ret1 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xbf16>

  %ret2 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xf32>
  func.return %ret0, %ret1, %ret2 : vector<8xf16>, vector<8xbf16>, vector<8xf32>
}


func.func @scaled_ext_packed_matrix_fp6(%v: vector<16xf6E2M3FN>, %scale: vector<4xf8E8M0FNU>) -> (vector<16xf16>, vector<16xbf16>, vector<16xf32>) {

  %ret0 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E2M3FN>, vector<4xf8E8M0FNU> -> vector<16xf16>

  %ret1 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E2M3FN>, vector<4xf8E8M0FNU> -> vector<16xbf16>

  %ret2 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E2M3FN>, vector<4xf8E8M0FNU> -> vector<16xf32>
  return %ret0, %ret1, %ret2: vector<16xf16>, vector<16xbf16>, vector<16xf32>
}

func.func @scaled_ext_packed_matrix_bf6(%v: vector<16xf6E3M2FN>, %scale: vector<4xf8E8M0FNU>) -> (vector<16xf16>, vector<16xbf16>, vector<16xf32>) {

  %ret0 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E3M2FN>, vector<4xf8E8M0FNU> -> vector<16xf16>

  %ret1 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E3M2FN>, vector<4xf8E8M0FNU> -> vector<16xbf16>

  %ret2 = amdgpu.scaled_ext_packed_matrix %v scale(%scale) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E3M2FN>, vector<4xf8E8M0FNU> -> vector<16xf32>
  return %ret0, %ret1, %ret2: vector<16xf16>, vector<16xbf16>, vector<16xf32>
}
"#,
            custom: r#"module {
  func.func @scaled_ext_packed_matrix_fp4(%arg0: vector<8xf4E2M1FN>, %arg1: vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>) {
    %0 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf4E2M1FN>, vector<4xf8E8M0FNU> -> vector<8xf16>
    %1 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf4E2M1FN>, vector<4xf8E8M0FNU> -> vector<8xbf16>
    %2 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf4E2M1FN>, vector<4xf8E8M0FNU> -> vector<8xf32>
    return %0, %1, %2 : vector<8xf16>, vector<8xbf16>, vector<8xf32>
  }
  func.func @scaled_ext_packed_matrix_fp8(%arg0: vector<8xf8E4M3FN>, %arg1: vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>) {
    %0 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E4M3FN>, vector<4xf8E8M0FNU> -> vector<8xf16>
    %1 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E4M3FN>, vector<4xf8E8M0FNU> -> vector<8xbf16>
    %2 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E4M3FN>, vector<4xf8E8M0FNU> -> vector<8xf32>
    return %0, %1, %2 : vector<8xf16>, vector<8xbf16>, vector<8xf32>
  }
  func.func @scaled_ext_packed_matrix_bf8(%arg0: vector<8xf8E5M2>, %arg1: vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>) {
    %0 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xf16>
    %1 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xbf16>
    %2 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<8xf8E5M2>, vector<4xf8E8M0FNU> -> vector<8xf32>
    return %0, %1, %2 : vector<8xf16>, vector<8xbf16>, vector<8xf32>
  }
  func.func @scaled_ext_packed_matrix_fp6(%arg0: vector<16xf6E2M3FN>, %arg1: vector<4xf8E8M0FNU>) -> (vector<16xf16>, vector<16xbf16>, vector<16xf32>) {
    %0 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E2M3FN>, vector<4xf8E8M0FNU> -> vector<16xf16>
    %1 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E2M3FN>, vector<4xf8E8M0FNU> -> vector<16xbf16>
    %2 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E2M3FN>, vector<4xf8E8M0FNU> -> vector<16xf32>
    return %0, %1, %2 : vector<16xf16>, vector<16xbf16>, vector<16xf32>
  }
  func.func @scaled_ext_packed_matrix_bf6(%arg0: vector<16xf6E3M2FN>, %arg1: vector<4xf8E8M0FNU>) -> (vector<16xf16>, vector<16xbf16>, vector<16xf32>) {
    %0 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E3M2FN>, vector<4xf8E8M0FNU> -> vector<16xf16>
    %1 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E3M2FN>, vector<4xf8E8M0FNU> -> vector<16xbf16>
    %2 = amdgpu.scaled_ext_packed_matrix %arg0 scale(%arg1) blockSize(32) firstScaleLane(0) firstScaleByte(0) : vector<16xf6E3M2FN>, vector<4xf8E8M0FNU> -> vector<16xf32>
    return %0, %1, %2 : vector<16xf16>, vector<16xbf16>, vector<16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf4E2M1FN>, vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>), sym_name = "scaled_ext_packed_matrix_fp4"}> ({
  ^bb0(%arg8: vector<8xf4E2M1FN>, %arg9: vector<4xf8E8M0FNU>):
    %12 = "amdgpu.scaled_ext_packed_matrix"(%arg8, %arg9) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf4E2M1FN>, vector<4xf8E8M0FNU>) -> vector<8xf16>
    %13 = "amdgpu.scaled_ext_packed_matrix"(%arg8, %arg9) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf4E2M1FN>, vector<4xf8E8M0FNU>) -> vector<8xbf16>
    %14 = "amdgpu.scaled_ext_packed_matrix"(%arg8, %arg9) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf4E2M1FN>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    "func.return"(%12, %13, %14) : (vector<8xf16>, vector<8xbf16>, vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf8E4M3FN>, vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>), sym_name = "scaled_ext_packed_matrix_fp8"}> ({
  ^bb0(%arg6: vector<8xf8E4M3FN>, %arg7: vector<4xf8E8M0FNU>):
    %9 = "amdgpu.scaled_ext_packed_matrix"(%arg6, %arg7) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf8E4M3FN>, vector<4xf8E8M0FNU>) -> vector<8xf16>
    %10 = "amdgpu.scaled_ext_packed_matrix"(%arg6, %arg7) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf8E4M3FN>, vector<4xf8E8M0FNU>) -> vector<8xbf16>
    %11 = "amdgpu.scaled_ext_packed_matrix"(%arg6, %arg7) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf8E4M3FN>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    "func.return"(%9, %10, %11) : (vector<8xf16>, vector<8xbf16>, vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf8E5M2>, vector<4xf8E8M0FNU>) -> (vector<8xf16>, vector<8xbf16>, vector<8xf32>), sym_name = "scaled_ext_packed_matrix_bf8"}> ({
  ^bb0(%arg4: vector<8xf8E5M2>, %arg5: vector<4xf8E8M0FNU>):
    %6 = "amdgpu.scaled_ext_packed_matrix"(%arg4, %arg5) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf8E5M2>, vector<4xf8E8M0FNU>) -> vector<8xf16>
    %7 = "amdgpu.scaled_ext_packed_matrix"(%arg4, %arg5) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf8E5M2>, vector<4xf8E8M0FNU>) -> vector<8xbf16>
    %8 = "amdgpu.scaled_ext_packed_matrix"(%arg4, %arg5) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<8xf8E5M2>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    "func.return"(%6, %7, %8) : (vector<8xf16>, vector<8xbf16>, vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf6E2M3FN>, vector<4xf8E8M0FNU>) -> (vector<16xf16>, vector<16xbf16>, vector<16xf32>), sym_name = "scaled_ext_packed_matrix_fp6"}> ({
  ^bb0(%arg2: vector<16xf6E2M3FN>, %arg3: vector<4xf8E8M0FNU>):
    %3 = "amdgpu.scaled_ext_packed_matrix"(%arg2, %arg3) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<16xf6E2M3FN>, vector<4xf8E8M0FNU>) -> vector<16xf16>
    %4 = "amdgpu.scaled_ext_packed_matrix"(%arg2, %arg3) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<16xf6E2M3FN>, vector<4xf8E8M0FNU>) -> vector<16xbf16>
    %5 = "amdgpu.scaled_ext_packed_matrix"(%arg2, %arg3) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<16xf6E2M3FN>, vector<4xf8E8M0FNU>) -> vector<16xf32>
    "func.return"(%3, %4, %5) : (vector<16xf16>, vector<16xbf16>, vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf6E3M2FN>, vector<4xf8E8M0FNU>) -> (vector<16xf16>, vector<16xbf16>, vector<16xf32>), sym_name = "scaled_ext_packed_matrix_bf6"}> ({
  ^bb0(%arg0: vector<16xf6E3M2FN>, %arg1: vector<4xf8E8M0FNU>):
    %0 = "amdgpu.scaled_ext_packed_matrix"(%arg0, %arg1) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<16xf6E3M2FN>, vector<4xf8E8M0FNU>) -> vector<16xf16>
    %1 = "amdgpu.scaled_ext_packed_matrix"(%arg0, %arg1) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<16xf6E3M2FN>, vector<4xf8E8M0FNU>) -> vector<16xbf16>
    %2 = "amdgpu.scaled_ext_packed_matrix"(%arg0, %arg1) <{blockSize = 32 : i32, firstScaleByte = 0 : i32, firstScaleLane = 0 : i32}> : (vector<16xf6E3M2FN>, vector<4xf8E8M0FNU>) -> vector<16xf32>
    "func.return"(%0, %1, %2) : (vector<16xf16>, vector<16xbf16>, vector<16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_4 {
            input: r#"func.func @mfma_to_rocdl(%arg0 : vector<8xf16>, %arg1 : vector<16xf32>,
                    %arg2 : vector<4xf32>, %arg3 : vector<8xbf16>,
                    %arg4 : vector<16xi8>, %arg5 : vector<16xi32>,
                    %arg6 : vector<4xi32>, %arg7 : vector<32xf8E4M3FN>,
                    %arg8 : vector<32xf8E5M2>, %arg9 : vector<32xf6E2M3FN>,
                    %arg10 : vector<32xf6E3M2FN>, %arg11 : vector<32xf4E2M1FN>) {

  amdgpu.mfma 32x32x16 %arg0 * %arg0 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<8xf16>, vector<8xf16>, vector<16xf32>
  amdgpu.mfma 16x16x32 %arg0 * %arg0 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<8xf16>, vector<8xf16>, vector<4xf32>
  amdgpu.mfma 32x32x16 %arg3 * %arg3 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<8xbf16>, vector<8xbf16>, vector<16xf32>
  amdgpu.mfma 16x16x32 %arg3 * %arg3 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<8xbf16>, vector<8xbf16>, vector<4xf32>
  amdgpu.mfma 32x32x32 %arg4 * %arg4 + %arg5 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<16xi8>, vector<16xi8>, vector<16xi32>
  amdgpu.mfma 16x16x64 %arg4 * %arg4 + %arg6 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<16xi8>, vector<16xi8>, vector<4xi32>

  amdgpu.mfma 32x32x64 %arg7 * %arg7 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<16xf32>
  amdgpu.mfma 16x16x128 %arg7 * %arg7 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<4xf32>
  amdgpu.mfma 32x32x64 %arg8 * %arg8 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<16xf32>
  amdgpu.mfma 16x16x128 %arg8 * %arg8 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<4xf32>
  amdgpu.mfma 32x32x64 %arg9 * %arg9 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<16xf32>
  amdgpu.mfma 16x16x128 %arg9 * %arg9 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<4xf32>
  amdgpu.mfma 32x32x64 %arg10 * %arg10 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<16xf32>
  amdgpu.mfma 16x16x128 %arg10 * %arg10 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<4xf32>
  amdgpu.mfma 32x32x64 %arg11 * %arg11 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<16xf32>
  amdgpu.mfma 16x16x128 %arg11 * %arg11 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>

  amdgpu.mfma 32x32x64 %arg9 * %arg11 + %arg1 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf6E2M3FN>, vector<32xf4E2M1FN>, vector<16xf32>
  amdgpu.mfma 16x16x128 %arg9 * %arg11 + %arg2 { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : vector<32xf6E2M3FN>, vector<32xf4E2M1FN>, vector<4xf32>

  func.return
}


func.func @scaled_mfma_to_rocdl(%arg0 : vector<16xf32>,
                                %arg1 : vector<4xf32>,       %arg2 : vector<32xf8E4M3FN>,
                                %arg3 : vector<32xf8E5M2>,   %arg4 : vector<32xf6E2M3FN>,
                                %arg5 : vector<32xf6E3M2FN>, %arg6 : vector<32xf4E2M1FN>,
                                %arg7 : vector<4xf8E8M0FNU>, %arg8 : f8E8M0FNU) {


  amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg2) * (%arg8[1] * %arg2) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf8E4M3FN>, f8E8M0FNU, vector<32xf8E4M3FN>, vector<16xf32>
  amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg2) * (%arg8[1] * %arg2) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf8E4M3FN>, f8E8M0FNU, vector<32xf8E4M3FN>, vector<4xf32>


  amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg3) * (%arg8[1] * %arg3) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf8E5M2>, f8E8M0FNU, vector<32xf8E5M2>, vector<16xf32>
  amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg3) * (%arg8[1] * %arg3) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf8E5M2>, f8E8M0FNU, vector<32xf8E5M2>, vector<4xf32>


  amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg4) * (%arg8[1] * %arg4) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf6E2M3FN>, f8E8M0FNU, vector<32xf6E2M3FN>, vector<16xf32>
  amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg4) * (%arg8[1] * %arg4) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf6E2M3FN>, f8E8M0FNU, vector<32xf6E2M3FN>, vector<4xf32>


  amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg5) * (%arg8[1] * %arg5) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf6E3M2FN>, f8E8M0FNU, vector<32xf6E3M2FN>, vector<16xf32>
  amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg5) * (%arg8[1] * %arg5) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf6E3M2FN>, f8E8M0FNU, vector<32xf6E3M2FN>, vector<4xf32>


  amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg6) * (%arg8[1] * %arg6) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, f8E8M0FNU, vector<32xf4E2M1FN>, vector<16xf32>
  amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg6) * (%arg8[1] * %arg6) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, f8E8M0FNU, vector<32xf4E2M1FN>, vector<4xf32>

  func.return
}
"#,
            custom: r#"module {
  func.func @mfma_to_rocdl(%arg0: vector<8xf16>, %arg1: vector<16xf32>, %arg2: vector<4xf32>, %arg3: vector<8xbf16>, %arg4: vector<16xi8>, %arg5: vector<16xi32>, %arg6: vector<4xi32>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<32xf6E2M3FN>, %arg10: vector<32xf6E3M2FN>, %arg11: vector<32xf4E2M1FN>) {
    %0 = amdgpu.mfma 32x32x16 %arg0 * %arg0 + %arg1 blgp = none : vector<8xf16>, vector<8xf16>, vector<16xf32>
    %1 = amdgpu.mfma 16x16x32 %arg0 * %arg0 + %arg2 blgp = none : vector<8xf16>, vector<8xf16>, vector<4xf32>
    %2 = amdgpu.mfma 32x32x16 %arg3 * %arg3 + %arg1 blgp = none : vector<8xbf16>, vector<8xbf16>, vector<16xf32>
    %3 = amdgpu.mfma 16x16x32 %arg3 * %arg3 + %arg2 blgp = none : vector<8xbf16>, vector<8xbf16>, vector<4xf32>
    %4 = amdgpu.mfma 32x32x32 %arg4 * %arg4 + %arg5 blgp = none : vector<16xi8>, vector<16xi8>, vector<16xi32>
    %5 = amdgpu.mfma 16x16x64 %arg4 * %arg4 + %arg6 blgp = none : vector<16xi8>, vector<16xi8>, vector<4xi32>
    %6 = amdgpu.mfma 32x32x64 %arg7 * %arg7 + %arg1 blgp = none : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<16xf32>
    %7 = amdgpu.mfma 16x16x128 %arg7 * %arg7 + %arg2 blgp = none : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<4xf32>
    %8 = amdgpu.mfma 32x32x64 %arg8 * %arg8 + %arg1 blgp = none : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<16xf32>
    %9 = amdgpu.mfma 16x16x128 %arg8 * %arg8 + %arg2 blgp = none : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<4xf32>
    %10 = amdgpu.mfma 32x32x64 %arg9 * %arg9 + %arg1 blgp = none : vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<16xf32>
    %11 = amdgpu.mfma 16x16x128 %arg9 * %arg9 + %arg2 blgp = none : vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<4xf32>
    %12 = amdgpu.mfma 32x32x64 %arg10 * %arg10 + %arg1 blgp = none : vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<16xf32>
    %13 = amdgpu.mfma 16x16x128 %arg10 * %arg10 + %arg2 blgp = none : vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<4xf32>
    %14 = amdgpu.mfma 32x32x64 %arg11 * %arg11 + %arg1 blgp = none : vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<16xf32>
    %15 = amdgpu.mfma 16x16x128 %arg11 * %arg11 + %arg2 blgp = none : vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>
    %16 = amdgpu.mfma 32x32x64 %arg9 * %arg11 + %arg1 blgp = none : vector<32xf6E2M3FN>, vector<32xf4E2M1FN>, vector<16xf32>
    %17 = amdgpu.mfma 16x16x128 %arg9 * %arg11 + %arg2 blgp = none : vector<32xf6E2M3FN>, vector<32xf4E2M1FN>, vector<4xf32>
    return
  }
  func.func @scaled_mfma_to_rocdl(%arg0: vector<16xf32>, %arg1: vector<4xf32>, %arg2: vector<32xf8E4M3FN>, %arg3: vector<32xf8E5M2>, %arg4: vector<32xf6E2M3FN>, %arg5: vector<32xf6E3M2FN>, %arg6: vector<32xf4E2M1FN>, %arg7: vector<4xf8E8M0FNU>, %arg8: f8E8M0FNU) {
    %0 = amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg2) * (%arg8[1] * %arg2) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf8E4M3FN>, f8E8M0FNU, vector<32xf8E4M3FN>, vector<16xf32>
    %1 = amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg2) * (%arg8[1] * %arg2) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf8E4M3FN>, f8E8M0FNU, vector<32xf8E4M3FN>, vector<4xf32>
    %2 = amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg3) * (%arg8[1] * %arg3) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf8E5M2>, f8E8M0FNU, vector<32xf8E5M2>, vector<16xf32>
    %3 = amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg3) * (%arg8[1] * %arg3) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf8E5M2>, f8E8M0FNU, vector<32xf8E5M2>, vector<4xf32>
    %4 = amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg4) * (%arg8[1] * %arg4) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf6E2M3FN>, f8E8M0FNU, vector<32xf6E2M3FN>, vector<16xf32>
    %5 = amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg4) * (%arg8[1] * %arg4) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf6E2M3FN>, f8E8M0FNU, vector<32xf6E2M3FN>, vector<4xf32>
    %6 = amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg5) * (%arg8[1] * %arg5) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf6E3M2FN>, f8E8M0FNU, vector<32xf6E3M2FN>, vector<16xf32>
    %7 = amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg5) * (%arg8[1] * %arg5) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf6E3M2FN>, f8E8M0FNU, vector<32xf6E3M2FN>, vector<4xf32>
    %8 = amdgpu.scaled_mfma 32x32x64 (%arg7[0] * %arg6) * (%arg8[1] * %arg6) + %arg0 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, f8E8M0FNU, vector<32xf4E2M1FN>, vector<16xf32>
    %9 = amdgpu.scaled_mfma 16x16x128 (%arg7[0] * %arg6) * (%arg8[1] * %arg6) + %arg1 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, f8E8M0FNU, vector<32xf4E2M1FN>, vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf16>, vector<16xf32>, vector<4xf32>, vector<8xbf16>, vector<16xi8>, vector<16xi32>, vector<4xi32>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<32xf6E2M3FN>, vector<32xf6E3M2FN>, vector<32xf4E2M1FN>) -> (), sym_name = "mfma_to_rocdl"}> ({
  ^bb0(%arg9: vector<8xf16>, %arg10: vector<16xf32>, %arg11: vector<4xf32>, %arg12: vector<8xbf16>, %arg13: vector<16xi8>, %arg14: vector<16xi32>, %arg15: vector<4xi32>, %arg16: vector<32xf8E4M3FN>, %arg17: vector<32xf8E5M2>, %arg18: vector<32xf6E2M3FN>, %arg19: vector<32xf6E3M2FN>, %arg20: vector<32xf4E2M1FN>):
    %10 = "amdgpu.mfma"(%arg9, %arg9, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 16 : i32, m = 32 : i32, n = 32 : i32}> : (vector<8xf16>, vector<8xf16>, vector<16xf32>) -> vector<16xf32>
    %11 = "amdgpu.mfma"(%arg9, %arg9, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 32 : i32, m = 16 : i32, n = 16 : i32}> : (vector<8xf16>, vector<8xf16>, vector<4xf32>) -> vector<4xf32>
    %12 = "amdgpu.mfma"(%arg12, %arg12, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 16 : i32, m = 32 : i32, n = 32 : i32}> : (vector<8xbf16>, vector<8xbf16>, vector<16xf32>) -> vector<16xf32>
    %13 = "amdgpu.mfma"(%arg12, %arg12, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 32 : i32, m = 16 : i32, n = 16 : i32}> : (vector<8xbf16>, vector<8xbf16>, vector<4xf32>) -> vector<4xf32>
    %14 = "amdgpu.mfma"(%arg13, %arg13, %arg14) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 32 : i32, m = 32 : i32, n = 32 : i32}> : (vector<16xi8>, vector<16xi8>, vector<16xi32>) -> vector<16xi32>
    %15 = "amdgpu.mfma"(%arg13, %arg13, %arg15) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 64 : i32, m = 16 : i32, n = 16 : i32}> : (vector<16xi8>, vector<16xi8>, vector<4xi32>) -> vector<4xi32>
    %16 = "amdgpu.mfma"(%arg16, %arg16, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 64 : i32, m = 32 : i32, n = 32 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<16xf32>) -> vector<16xf32>
    %17 = "amdgpu.mfma"(%arg16, %arg16, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<4xf32>) -> vector<4xf32>
    %18 = "amdgpu.mfma"(%arg17, %arg17, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 64 : i32, m = 32 : i32, n = 32 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<16xf32>) -> vector<16xf32>
    %19 = "amdgpu.mfma"(%arg17, %arg17, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<4xf32>) -> vector<4xf32>
    %20 = "amdgpu.mfma"(%arg18, %arg18, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 64 : i32, m = 32 : i32, n = 32 : i32}> : (vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<16xf32>) -> vector<16xf32>
    %21 = "amdgpu.mfma"(%arg18, %arg18, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<4xf32>) -> vector<4xf32>
    %22 = "amdgpu.mfma"(%arg19, %arg19, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 64 : i32, m = 32 : i32, n = 32 : i32}> : (vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<16xf32>) -> vector<16xf32>
    %23 = "amdgpu.mfma"(%arg19, %arg19, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<4xf32>) -> vector<4xf32>
    %24 = "amdgpu.mfma"(%arg20, %arg20, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 64 : i32, m = 32 : i32, n = 32 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<16xf32>) -> vector<16xf32>
    %25 = "amdgpu.mfma"(%arg20, %arg20, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>) -> vector<4xf32>
    %26 = "amdgpu.mfma"(%arg18, %arg20, %arg10) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 64 : i32, m = 32 : i32, n = 32 : i32}> : (vector<32xf6E2M3FN>, vector<32xf4E2M1FN>, vector<16xf32>) -> vector<16xf32>
    %27 = "amdgpu.mfma"(%arg18, %arg20, %arg11) <{abid = 0 : i32, blgp = #rocdl<mfma_perm_b none>, blocks = 1 : i32, cbsz = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<32xf6E2M3FN>, vector<32xf4E2M1FN>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf32>, vector<4xf32>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<32xf6E2M3FN>, vector<32xf6E3M2FN>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> (), sym_name = "scaled_mfma_to_rocdl"}> ({
  ^bb0(%arg0: vector<16xf32>, %arg1: vector<4xf32>, %arg2: vector<32xf8E4M3FN>, %arg3: vector<32xf8E5M2>, %arg4: vector<32xf6E2M3FN>, %arg5: vector<32xf6E3M2FN>, %arg6: vector<32xf4E2M1FN>, %arg7: vector<4xf8E8M0FNU>, %arg8: f8E8M0FNU):
    %0 = "amdgpu.scaled_mfma"(%arg2, %arg2, %arg0, %arg7, %arg8) <{k = 64 : i32, m = 32 : i32, n = 32 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<16xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<16xf32>
    %1 = "amdgpu.scaled_mfma"(%arg2, %arg2, %arg1, %arg7, %arg8) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<4xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<4xf32>
    %2 = "amdgpu.scaled_mfma"(%arg3, %arg3, %arg0, %arg7, %arg8) <{k = 64 : i32, m = 32 : i32, n = 32 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<16xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<16xf32>
    %3 = "amdgpu.scaled_mfma"(%arg3, %arg3, %arg1, %arg7, %arg8) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<4xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<4xf32>
    %4 = "amdgpu.scaled_mfma"(%arg4, %arg4, %arg0, %arg7, %arg8) <{k = 64 : i32, m = 32 : i32, n = 32 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<16xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<16xf32>
    %5 = "amdgpu.scaled_mfma"(%arg4, %arg4, %arg1, %arg7, %arg8) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf6E2M3FN>, vector<32xf6E2M3FN>, vector<4xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<4xf32>
    %6 = "amdgpu.scaled_mfma"(%arg5, %arg5, %arg0, %arg7, %arg8) <{k = 64 : i32, m = 32 : i32, n = 32 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<16xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<16xf32>
    %7 = "amdgpu.scaled_mfma"(%arg5, %arg5, %arg1, %arg7, %arg8) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf6E3M2FN>, vector<32xf6E3M2FN>, vector<4xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<4xf32>
    %8 = "amdgpu.scaled_mfma"(%arg6, %arg6, %arg0, %arg7, %arg8) <{k = 64 : i32, m = 32 : i32, n = 32 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<16xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<16xf32>
    %9 = "amdgpu.scaled_mfma"(%arg6, %arg6, %arg1, %arg7, %arg8) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, scalesIdxA = 0 : i32, scalesIdxB = 1 : i32}> : (vector<32xf4E2M1FN>, vector<32xf4E2M1FN>, vector<4xf32>, vector<4xf8E8M0FNU>, f8E8M0FNU) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_5 {
            input: r#"func.func @wmma_k4(%arg0 : vector<2xf32>, %arg1 : vector<8xf32>) {
  amdgpu.wmma 16x16x4 %arg0 * %arg0 + %arg1 : vector<2xf32>, vector<2xf32>, vector<8xf32>
  return
}

func.func @wmma_k32(%arg0 : vector<16xf16>, %arg1 : vector<16xbf16>, %arg2 : vector<8xf32>,
                    %arg3 : vector<8xf16>, %arg4 : vector<8xbf16>) {
  amdgpu.wmma 16x16x32 %arg0 * %arg0 + %arg2 : vector<16xf16>, vector<16xf16>, vector<8xf32>

  amdgpu.wmma 16x16x32 %arg0 * %arg0 + %arg3 : vector<16xf16>, vector<16xf16>, vector<8xf16>

  amdgpu.wmma 16x16x32 %arg1 * %arg1 + %arg2 : vector<16xbf16>, vector<16xbf16>, vector<8xf32>

  amdgpu.wmma 16x16x32 %arg1 * %arg1 + %arg4 : vector<16xbf16>, vector<16xbf16>, vector<8xbf16>

  return
}

func.func @wmma_k64(%arg0 : vector<32xi8>, %arg1 : vector<32xf8E4M3FN>, %arg2 : vector<32xf8E5M2>,
                    %arg3 : vector<8xi32>, %arg4 : vector<8xf32>, %arg5 : vector<8xf16>) {
  amdgpu.wmma 16x16x64 %arg0 * %arg0 + %arg3 {clamp} : vector<32xi8>, vector<32xi8>, vector<8xi32>

  amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf16>

  amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf16>

  amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg4 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg5 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf16>

  amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg4 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf32>

  amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg5 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf16>

  return
}

func.func @wmma_k128(%arg0 : vector<64xf8E4M3FN>, %arg1 : vector<64xf8E5M2>,
                     %arg2 : vector<8xf32>, %arg3 : vector<8xf16>) {
  amdgpu.wmma 16x16x128 %arg0 * %arg0 + %arg2 : vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>

  amdgpu.wmma 16x16x128 %arg0 * %arg0 + %arg3 : vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>

  amdgpu.wmma 16x16x128 %arg0 * %arg1 + %arg2 : vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>

  amdgpu.wmma 16x16x128 %arg0 * %arg1 + %arg3 : vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>

  amdgpu.wmma 16x16x128 %arg1 * %arg1 + %arg2 : vector<64xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>

  amdgpu.wmma 16x16x128 %arg1 * %arg1 + %arg3 : vector<64xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>

  amdgpu.wmma 16x16x128 %arg1 * %arg0 + %arg2 : vector<64xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>

  amdgpu.wmma 16x16x128 %arg1 * %arg0 + %arg3 : vector<64xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>

  return
}

func.func @wmma_scale_16x16x128_fp8(%arg0 : vector<64xf8E4M3FN>, %arg1 : vector<64xf6E2M3FN>,
                                    %arg2 : vector<8xf32>, %arg3 : vector<4xf8E8M0FNU>) {
  %0 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg0) * (%arg3 * %arg0) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>

  %1 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg1) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 16 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<8xf32>

  func.return
}

func.func @wmma_scale_16x16x128_fp6(%arg0 : vector<64xf6E2M3FN>, %arg1 : vector<64xf6E3M2FN>,
                                    %arg2 : vector<8xf32>, %arg3 : vector<4xf8E8M0FNU>) {
  %0 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg0) * (%arg3 * %arg0) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<8xf32>

  %1 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg1) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<4xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<8xf32>

  func.return
}

func.func @wmma_scale_16x16x128_mixed(%arg0 : vector<64xf8E4M3FN>, %arg1 : vector<64xf6E2M3FN>,
                                      %arg2 : vector<64xf4E2M1FN>, %arg3 : vector<8xf32>,
                                      %arg4 : vector<4xf8E8M0FNU>, %arg5 : vector<4xf8E4M3FN>) {
  %0 = amdgpu.scaled_wmma 16x16x128 (%arg4 * %arg0) * (%arg5 * %arg2) + %arg3 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<4xf8E4M3FN>, vector<64xf4E2M1FN>, vector<8xf32>

  %1 = amdgpu.scaled_wmma 16x16x128 (%arg4 * %arg1) * (%arg5 * %arg2) + %arg3 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<4xf8E4M3FN>, vector<64xf4E2M1FN>, vector<8xf32>

  func.return
}

func.func @wmma_scale16_16x16x128_fp8(%arg0 : vector<64xf8E4M3FN>, %arg1 : vector<64xf6E3M2FN>,
                                      %arg2 : vector<8xf32>, %arg3 : vector<8xf8E8M0FNU>) {
  %0 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg0) * (%arg3 * %arg0) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<8xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>

  %1 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg1) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 16 : i32, b_first_scale_lane = 0 : i32} : vector<8xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<8xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<8xf32>

  func.return
}

func.func @wmma_scale_32x16x128_fp4(%arg0 : vector<128xf4E2M1FN>, %arg1 : vector<64xf4E2M1FN>,
                                    %arg2 : vector<16xf32>, %arg3 : vector<4xf8E4M3FN>) {
  %0 = amdgpu.scaled_wmma 32x16x128 (%arg3 * %arg0) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E4M3FN>, vector<128xf4E2M1FN>, vector<4xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>

  func.return
}

func.func @wmma_scale16_32x16x128_fp4(%arg0 : vector<128xf4E2M1FN>, %arg1 : vector<64xf4E2M1FN>,
                                      %arg2 : vector<16xf32>, %arg3 : vector<8xf8E4M3FN>) {
  %0 = amdgpu.scaled_wmma 32x16x128 (%arg3 * %arg0) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<8xf8E4M3FN>, vector<128xf4E2M1FN>, vector<8xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>

  func.return
}
"#,
            custom: r#"module {
  func.func @wmma_k4(%arg0: vector<2xf32>, %arg1: vector<8xf32>) {
    %0 = amdgpu.wmma 16x16x4 %arg0 * %arg0 + %arg1 : vector<2xf32>, vector<2xf32>, vector<8xf32>
    return
  }
  func.func @wmma_k32(%arg0: vector<16xf16>, %arg1: vector<16xbf16>, %arg2: vector<8xf32>, %arg3: vector<8xf16>, %arg4: vector<8xbf16>) {
    %0 = amdgpu.wmma 16x16x32 %arg0 * %arg0 + %arg2 : vector<16xf16>, vector<16xf16>, vector<8xf32>
    %1 = amdgpu.wmma 16x16x32 %arg0 * %arg0 + %arg3 : vector<16xf16>, vector<16xf16>, vector<8xf16>
    %2 = amdgpu.wmma 16x16x32 %arg1 * %arg1 + %arg2 : vector<16xbf16>, vector<16xbf16>, vector<8xf32>
    %3 = amdgpu.wmma 16x16x32 %arg1 * %arg1 + %arg4 : vector<16xbf16>, vector<16xbf16>, vector<8xbf16>
    return
  }
  func.func @wmma_k64(%arg0: vector<32xi8>, %arg1: vector<32xf8E4M3FN>, %arg2: vector<32xf8E5M2>, %arg3: vector<8xi32>, %arg4: vector<8xf32>, %arg5: vector<8xf16>) {
    %0 = amdgpu.wmma 16x16x64 %arg0 * %arg0 + %arg3 {clamp} : vector<32xi8>, vector<32xi8>, vector<8xi32>
    %1 = amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>
    %2 = amdgpu.wmma 16x16x64 %arg1 * %arg1 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf16>
    %3 = amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg4 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf32>
    %4 = amdgpu.wmma 16x16x64 %arg1 * %arg2 + %arg5 : vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf16>
    %5 = amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg4 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>
    %6 = amdgpu.wmma 16x16x64 %arg2 * %arg2 + %arg5 : vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf16>
    %7 = amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg4 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf32>
    %8 = amdgpu.wmma 16x16x64 %arg2 * %arg1 + %arg5 : vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf16>
    return
  }
  func.func @wmma_k128(%arg0: vector<64xf8E4M3FN>, %arg1: vector<64xf8E5M2>, %arg2: vector<8xf32>, %arg3: vector<8xf16>) {
    %0 = amdgpu.wmma 16x16x128 %arg0 * %arg0 + %arg2 : vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>
    %1 = amdgpu.wmma 16x16x128 %arg0 * %arg0 + %arg3 : vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>
    %2 = amdgpu.wmma 16x16x128 %arg0 * %arg1 + %arg2 : vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>
    %3 = amdgpu.wmma 16x16x128 %arg0 * %arg1 + %arg3 : vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>
    %4 = amdgpu.wmma 16x16x128 %arg1 * %arg1 + %arg2 : vector<64xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>
    %5 = amdgpu.wmma 16x16x128 %arg1 * %arg1 + %arg3 : vector<64xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>
    %6 = amdgpu.wmma 16x16x128 %arg1 * %arg0 + %arg2 : vector<64xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>
    %7 = amdgpu.wmma 16x16x128 %arg1 * %arg0 + %arg3 : vector<64xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>
    return
  }
  func.func @wmma_scale_16x16x128_fp8(%arg0: vector<64xf8E4M3FN>, %arg1: vector<64xf6E2M3FN>, %arg2: vector<8xf32>, %arg3: vector<4xf8E8M0FNU>) {
    %0 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg0) * (%arg3 * %arg0) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>
    %1 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg1) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 16 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<8xf32>
    return
  }
  func.func @wmma_scale_16x16x128_fp6(%arg0: vector<64xf6E2M3FN>, %arg1: vector<64xf6E3M2FN>, %arg2: vector<8xf32>, %arg3: vector<4xf8E8M0FNU>) {
    %0 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg0) * (%arg3 * %arg0) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<8xf32>
    %1 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg1) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<4xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<8xf32>
    return
  }
  func.func @wmma_scale_16x16x128_mixed(%arg0: vector<64xf8E4M3FN>, %arg1: vector<64xf6E2M3FN>, %arg2: vector<64xf4E2M1FN>, %arg3: vector<8xf32>, %arg4: vector<4xf8E8M0FNU>, %arg5: vector<4xf8E4M3FN>) {
    %0 = amdgpu.scaled_wmma 16x16x128 (%arg4 * %arg0) * (%arg5 * %arg2) + %arg3 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<4xf8E4M3FN>, vector<64xf4E2M1FN>, vector<8xf32>
    %1 = amdgpu.scaled_wmma 16x16x128 (%arg4 * %arg1) * (%arg5 * %arg2) + %arg3 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E8M0FNU>, vector<64xf6E2M3FN>, vector<4xf8E4M3FN>, vector<64xf4E2M1FN>, vector<8xf32>
    return
  }
  func.func @wmma_scale16_16x16x128_fp8(%arg0: vector<64xf8E4M3FN>, %arg1: vector<64xf6E3M2FN>, %arg2: vector<8xf32>, %arg3: vector<8xf8E8M0FNU>) {
    %0 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg0) * (%arg3 * %arg0) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<8xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf8E8M0FNU>, vector<64xf8E4M3FN>, vector<8xf32>
    %1 = amdgpu.scaled_wmma 16x16x128 (%arg3 * %arg1) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 16 : i32, b_first_scale_lane = 0 : i32} : vector<8xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<8xf8E8M0FNU>, vector<64xf6E3M2FN>, vector<8xf32>
    return
  }
  func.func @wmma_scale_32x16x128_fp4(%arg0: vector<128xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<16xf32>, %arg3: vector<4xf8E4M3FN>) {
    %0 = amdgpu.scaled_wmma 32x16x128 (%arg3 * %arg0) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<4xf8E4M3FN>, vector<128xf4E2M1FN>, vector<4xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>
    return
  }
  func.func @wmma_scale16_32x16x128_fp4(%arg0: vector<128xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<16xf32>, %arg3: vector<8xf8E4M3FN>) {
    %0 = amdgpu.scaled_wmma 32x16x128 (%arg3 * %arg0) * (%arg3 * %arg1) + %arg2 {a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32} : vector<8xf8E4M3FN>, vector<128xf4E2M1FN>, vector<8xf8E4M3FN>, vector<64xf4E2M1FN>, vector<16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<8xf32>) -> (), sym_name = "wmma_k4"}> ({
  ^bb0(%arg41: vector<2xf32>, %arg42: vector<8xf32>):
    %31 = "amdgpu.wmma"(%arg41, %arg41, %arg42) <{k = 4 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<2xf32>, vector<2xf32>, vector<8xf32>) -> vector<8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf16>, vector<16xbf16>, vector<8xf32>, vector<8xf16>, vector<8xbf16>) -> (), sym_name = "wmma_k32"}> ({
  ^bb0(%arg36: vector<16xf16>, %arg37: vector<16xbf16>, %arg38: vector<8xf32>, %arg39: vector<8xf16>, %arg40: vector<8xbf16>):
    %27 = "amdgpu.wmma"(%arg36, %arg36, %arg38) <{k = 32 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
    %28 = "amdgpu.wmma"(%arg36, %arg36, %arg39) <{k = 32 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xf16>, vector<16xf16>, vector<8xf16>) -> vector<8xf16>
    %29 = "amdgpu.wmma"(%arg37, %arg37, %arg38) <{k = 32 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> vector<8xf32>
    %30 = "amdgpu.wmma"(%arg37, %arg37, %arg40) <{k = 32 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<16xbf16>, vector<16xbf16>, vector<8xbf16>) -> vector<8xbf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<32xi8>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xi32>, vector<8xf32>, vector<8xf16>) -> (), sym_name = "wmma_k64"}> ({
  ^bb0(%arg30: vector<32xi8>, %arg31: vector<32xf8E4M3FN>, %arg32: vector<32xf8E5M2>, %arg33: vector<8xi32>, %arg34: vector<8xf32>, %arg35: vector<8xf16>):
    %18 = "amdgpu.wmma"(%arg30, %arg30, %arg33) <{clamp, k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xi8>, vector<32xi8>, vector<8xi32>) -> vector<8xi32>
    %19 = "amdgpu.wmma"(%arg31, %arg31, %arg34) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf32>) -> vector<8xf32>
    %20 = "amdgpu.wmma"(%arg31, %arg31, %arg35) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E4M3FN>, vector<8xf16>) -> vector<8xf16>
    %21 = "amdgpu.wmma"(%arg31, %arg32, %arg34) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf32>) -> vector<8xf32>
    %22 = "amdgpu.wmma"(%arg31, %arg32, %arg35) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<8xf16>) -> vector<8xf16>
    %23 = "amdgpu.wmma"(%arg32, %arg32, %arg34) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf32>) -> vector<8xf32>
    %24 = "amdgpu.wmma"(%arg32, %arg32, %arg35) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E5M2>, vector<8xf16>) -> vector<8xf16>
    %25 = "amdgpu.wmma"(%arg32, %arg31, %arg34) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf32>) -> vector<8xf32>
    %26 = "amdgpu.wmma"(%arg32, %arg31, %arg35) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<32xf8E5M2>, vector<32xf8E4M3FN>, vector<8xf16>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>, vector<8xf16>) -> (), sym_name = "wmma_k128"}> ({
  ^bb0(%arg26: vector<64xf8E4M3FN>, %arg27: vector<64xf8E5M2>, %arg28: vector<8xf32>, %arg29: vector<8xf16>):
    %10 = "amdgpu.wmma"(%arg26, %arg26, %arg28) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>) -> vector<8xf32>
    %11 = "amdgpu.wmma"(%arg26, %arg26, %arg29) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>) -> vector<8xf16>
    %12 = "amdgpu.wmma"(%arg26, %arg27, %arg28) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>) -> vector<8xf32>
    %13 = "amdgpu.wmma"(%arg26, %arg27, %arg29) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>) -> vector<8xf16>
    %14 = "amdgpu.wmma"(%arg27, %arg27, %arg28) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>) -> vector<8xf32>
    %15 = "amdgpu.wmma"(%arg27, %arg27, %arg29) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>) -> vector<8xf16>
    %16 = "amdgpu.wmma"(%arg27, %arg26, %arg28) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>) -> vector<8xf32>
    %17 = "amdgpu.wmma"(%arg27, %arg26, %arg29) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, subwordOffset = 0 : i32}> : (vector<64xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>) -> vector<8xf16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<64xf8E4M3FN>, vector<64xf6E2M3FN>, vector<8xf32>, vector<4xf8E8M0FNU>) -> (), sym_name = "wmma_scale_16x16x128_fp8"}> ({
  ^bb0(%arg22: vector<64xf8E4M3FN>, %arg23: vector<64xf6E2M3FN>, %arg24: vector<8xf32>, %arg25: vector<4xf8E8M0FNU>):
    %8 = "amdgpu.scaled_wmma"(%arg22, %arg22, %arg24, %arg25, %arg25) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    %9 = "amdgpu.scaled_wmma"(%arg23, %arg23, %arg24, %arg25, %arg25) <{a_first_scale_lane = 16 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf6E2M3FN>, vector<64xf6E2M3FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<64xf6E2M3FN>, vector<64xf6E3M2FN>, vector<8xf32>, vector<4xf8E8M0FNU>) -> (), sym_name = "wmma_scale_16x16x128_fp6"}> ({
  ^bb0(%arg18: vector<64xf6E2M3FN>, %arg19: vector<64xf6E3M2FN>, %arg20: vector<8xf32>, %arg21: vector<4xf8E8M0FNU>):
    %6 = "amdgpu.scaled_wmma"(%arg18, %arg18, %arg20, %arg21, %arg21) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf6E2M3FN>, vector<64xf6E2M3FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    %7 = "amdgpu.scaled_wmma"(%arg19, %arg19, %arg20, %arg21, %arg21) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf6E3M2FN>, vector<64xf6E3M2FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E8M0FNU>) -> vector<8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<64xf8E4M3FN>, vector<64xf6E2M3FN>, vector<64xf4E2M1FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E4M3FN>) -> (), sym_name = "wmma_scale_16x16x128_mixed"}> ({
  ^bb0(%arg12: vector<64xf8E4M3FN>, %arg13: vector<64xf6E2M3FN>, %arg14: vector<64xf4E2M1FN>, %arg15: vector<8xf32>, %arg16: vector<4xf8E8M0FNU>, %arg17: vector<4xf8E4M3FN>):
    %4 = "amdgpu.scaled_wmma"(%arg12, %arg14, %arg15, %arg16, %arg17) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf8E4M3FN>, vector<64xf4E2M1FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E4M3FN>) -> vector<8xf32>
    %5 = "amdgpu.scaled_wmma"(%arg13, %arg14, %arg15, %arg16, %arg17) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf6E2M3FN>, vector<64xf4E2M1FN>, vector<8xf32>, vector<4xf8E8M0FNU>, vector<4xf8E4M3FN>) -> vector<8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<64xf8E4M3FN>, vector<64xf6E3M2FN>, vector<8xf32>, vector<8xf8E8M0FNU>) -> (), sym_name = "wmma_scale16_16x16x128_fp8"}> ({
  ^bb0(%arg8: vector<64xf8E4M3FN>, %arg9: vector<64xf6E3M2FN>, %arg10: vector<8xf32>, %arg11: vector<8xf8E8M0FNU>):
    %2 = "amdgpu.scaled_wmma"(%arg8, %arg8, %arg10, %arg11, %arg11) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<8xf8E8M0FNU>, vector<8xf8E8M0FNU>) -> vector<8xf32>
    %3 = "amdgpu.scaled_wmma"(%arg9, %arg9, %arg10, %arg11, %arg11) <{a_first_scale_lane = 16 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 16 : i32, n = 16 : i32}> : (vector<64xf6E3M2FN>, vector<64xf6E3M2FN>, vector<8xf32>, vector<8xf8E8M0FNU>, vector<8xf8E8M0FNU>) -> vector<8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<128xf4E2M1FN>, vector<64xf4E2M1FN>, vector<16xf32>, vector<4xf8E4M3FN>) -> (), sym_name = "wmma_scale_32x16x128_fp4"}> ({
  ^bb0(%arg4: vector<128xf4E2M1FN>, %arg5: vector<64xf4E2M1FN>, %arg6: vector<16xf32>, %arg7: vector<4xf8E4M3FN>):
    %1 = "amdgpu.scaled_wmma"(%arg4, %arg5, %arg6, %arg7, %arg7) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 32 : i32, n = 16 : i32}> : (vector<128xf4E2M1FN>, vector<64xf4E2M1FN>, vector<16xf32>, vector<4xf8E4M3FN>, vector<4xf8E4M3FN>) -> vector<16xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<128xf4E2M1FN>, vector<64xf4E2M1FN>, vector<16xf32>, vector<8xf8E4M3FN>) -> (), sym_name = "wmma_scale16_32x16x128_fp4"}> ({
  ^bb0(%arg0: vector<128xf4E2M1FN>, %arg1: vector<64xf4E2M1FN>, %arg2: vector<16xf32>, %arg3: vector<8xf8E4M3FN>):
    %0 = "amdgpu.scaled_wmma"(%arg0, %arg1, %arg2, %arg3, %arg3) <{a_first_scale_lane = 0 : i32, b_first_scale_lane = 0 : i32, k = 128 : i32, m = 32 : i32, n = 16 : i32}> : (vector<128xf4E2M1FN>, vector<64xf4E2M1FN>, vector<16xf32>, vector<8xf8E4M3FN>, vector<8xf8E4M3FN>) -> vector<16xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_6 {
            input: r#"func.func @memory_counter_wait_tensor() {
  amdgpu.memory_counter_wait tensor(3)

  return
}
"#,
            custom: r#"module {
  func.func @memory_counter_wait_tensor() {
    amdgpu.memory_counter_wait tensor(3)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "memory_counter_wait_tensor"}> ({
    "amdgpu.memory_counter_wait"() <{tensor = 3 : i32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_7 {
            input: r#"func.func @calee(%arg0 : f32) -> f32 {
  %0 = amdgpu.permlane_swap %arg0 32 : f32
  func.return %0 : f32
}

func.func @caller(%arg0 : f32) -> f32 {
  %0 = call @calee(%arg0) : (f32) -> f32
  func.return %0 : f32
}
"#,
            custom: r#"module {
  func.func @calee(%arg0: f32) -> f32 {
    %0 = amdgpu.permlane_swap %arg0 32 : f32
    return %0 : f32
  }
  func.func @caller(%arg0: f32) -> f32 {
    %0 = call @calee(%arg0) : (f32) -> f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "calee"}> ({
  ^bb0(%arg1: f32):
    %1 = "amdgpu.permlane_swap"(%arg1) <{bound_ctrl = false, fetch_inactive = false, row_length = 32 : i32}> : (f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "caller"}> ({
  ^bb0(%arg0: f32):
    %0 = "func.call"(%arg0) <{callee = @calee}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_8 {
            input: r#"func.func @transpose_load_to_rocdl_8xi8(%idx1 : index, %idx2 : index, %wgmem : memref<128x128xi8, 3>) -> vector<8xi8> {
  %0 = amdgpu.transpose_load %wgmem[%idx1, %idx2] : memref<128x128xi8, 3> -> vector<8xi8>
  return %0 : vector<8xi8>
}
"#,
            custom: r#"module {
  func.func @transpose_load_to_rocdl_8xi8(%arg0: index, %arg1: index, %arg2: memref<128x128xi8, 3>) -> vector<8xi8> {
    %0 = amdgpu.transpose_load %arg2[%arg0, %arg1] : memref<128x128xi8, 3> -> vector<8xi8>
    return %0 : vector<8xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, memref<128x128xi8, 3>) -> vector<8xi8>, sym_name = "transpose_load_to_rocdl_8xi8"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: memref<128x128xi8, 3>):
    %0 = "amdgpu.transpose_load"(%arg2, %arg0, %arg1) : (memref<128x128xi8, 3>, index, index) -> vector<8xi8>
    "func.return"(%0) : (vector<8xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_9 {
            input: r#"func.func @global_transpose_load_8xi8(%i : index, %j : index,
    %src : memref<128x256xi8, #gpu.address_space<global>>) -> vector<8xi8> {
  %0 = amdgpu.global_transpose_load %src[%i, %j]
         : memref<128x256xi8, #gpu.address_space<global>> -> vector<8xi8>
  return %0 : vector<8xi8>
}
"#,
            custom: r#"module {
  func.func @global_transpose_load_8xi8(%arg0: index, %arg1: index, %arg2: memref<128x256xi8, #gpu.address_space<global>>) -> vector<8xi8> {
    %0 = amdgpu.global_transpose_load %arg2[%arg0, %arg1] : memref<128x256xi8, #gpu.address_space<global>> -> vector<8xi8>
    return %0 : vector<8xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, memref<128x256xi8, #gpu.address_space<global>>) -> vector<8xi8>, sym_name = "global_transpose_load_8xi8"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: memref<128x256xi8, #gpu.address_space<global>>):
    %0 = "amdgpu.global_transpose_load"(%arg2, %arg0, %arg1) : (memref<128x256xi8, #gpu.address_space<global>>, index, index) -> vector<8xi8>
    "func.return"(%0) : (vector<8xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_10 {
            input: r#"func.func @fold_gather_to_lds_of_cast(%global: memref<128x72xf32, 1>, %lds: memref<64x64xf32, 3>) {
  %c0 = arith.constant 0 : index
  %0 = memref.cast %global : memref<128x72xf32, 1> to memref<?x?xf32, 1>
  amdgpu.gather_to_lds %0[%c0, %c0], %lds[%c0, %c0]
    : f32, memref<?x?xf32, 1>, memref<64x64xf32, 3>
  func.return
}
"#,
            custom: r#"module {
  func.func @fold_gather_to_lds_of_cast(%arg0: memref<128x72xf32, 1>, %arg1: memref<64x64xf32, 3>) {
    %c0 = arith.constant 0 : index
    %cast = memref.cast %arg0 : memref<128x72xf32, 1> to memref<?x?xf32, 1>
    amdgpu.gather_to_lds %cast[%c0, %c0], %arg1[%c0, %c0] : f32, memref<?x?xf32, 1>, memref<64x64xf32, 3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x72xf32, 1>, memref<64x64xf32, 3>) -> (), sym_name = "fold_gather_to_lds_of_cast"}> ({
  ^bb0(%arg0: memref<128x72xf32, 1>, %arg1: memref<64x64xf32, 3>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.cast"(%arg0) : (memref<128x72xf32, 1>) -> memref<?x?xf32, 1>
    "amdgpu.gather_to_lds"(%1, %0, %0, %arg1, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 1, 2>, transferType = f32}> : (memref<?x?xf32, 1>, index, index, memref<64x64xf32, 3>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_11 {
            input: r#"func.func @make_dma_base(%idx: index, %mem: memref<8xi32, #gpu.address_space<global>>, %smem: memref<8xi32,#gpu.address_space<workgroup>>) -> (!amdgpu.tdm_base<i32>) {








  %0 = amdgpu.make_dma_base %mem[%idx], %smem[%idx] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>

  func.return %0 : !amdgpu.tdm_base<i32>
}
"#,
            custom: r#"module {
  func.func @make_dma_base(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_base<i32> {
    %0 = amdgpu.make_dma_base %arg1[%arg0], %arg2[%arg0] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
    return %0 : !amdgpu.tdm_base<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_base<i32>, sym_name = "make_dma_base"}> ({
  ^bb0(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>):
    %0 = "amdgpu.make_dma_base"(%arg1, %arg0, %arg2, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (memref<8xi32, #gpu.address_space<global>>, index, memref<8xi32, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_base<i32>
    "func.return"(%0) : (!amdgpu.tdm_base<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_12 {
            input: r#"func.func @global_load_async_to_lds_true_mask(%src: memref<16xf32, #gpu.address_space<global>>, %dst: memref<16xf32, #gpu.address_space<workgroup>>) {
  %c0 = arith.constant 0 : index
  %true = arith.constant true
  amdgpu.global_load_async_to_lds %src[%c0], %dst[%c0], %true
    : f32, memref<16xf32, #gpu.address_space<global>>,
      memref<16xf32, #gpu.address_space<workgroup>>
  func.return
}
"#,
            custom: r#"module {
  func.func @global_load_async_to_lds_true_mask(%arg0: memref<16xf32, #gpu.address_space<global>>, %arg1: memref<16xf32, #gpu.address_space<workgroup>>) {
    %c0 = arith.constant 0 : index
    %true = arith.constant true
    amdgpu.global_load_async_to_lds %arg0[%c0], %arg1[%c0], %true : f32, memref<16xf32, #gpu.address_space<global>>, memref<16xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16xf32, #gpu.address_space<global>>, memref<16xf32, #gpu.address_space<workgroup>>) -> (), sym_name = "global_load_async_to_lds_true_mask"}> ({
  ^bb0(%arg0: memref<16xf32, #gpu.address_space<global>>, %arg1: memref<16xf32, #gpu.address_space<workgroup>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = true}> : () -> i1
    "amdgpu.global_load_async_to_lds"(%arg0, %0, %arg1, %0, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, transferType = f32}> : (memref<16xf32, #gpu.address_space<global>>, index, memref<16xf32, #gpu.address_space<workgroup>>, index, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_13 {
            input: r#"#gpu_lds_addrspace = #gpu.address_space<workgroup>
#gpu_global_addrspace = #gpu.address_space<global>

func.func @test_make_gather_dma_base_nop(%mem: memref<64x128xf16, #gpu_global_addrspace>, %lds: memref<64x64xf16, #gpu_lds_addrspace>, %global_i: index, %global_j: index, %lds_i: index, %lds_j: index) -> !amdgpu.tdm_gather_base<f16, i16> {

  %base = amdgpu.make_gather_dma_base %mem[%global_i, %global_j], %lds[%lds_i, %lds_j]
    : memref<64x128xf16, #gpu_global_addrspace>, memref<64x64xf16, #gpu_lds_addrspace> -> !amdgpu.tdm_gather_base<f16, i16>
  func.return %base : !amdgpu.tdm_gather_base<f16, i16>
}
"#,
            custom: r#"module {
  func.func @test_make_gather_dma_base_nop(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index) -> !amdgpu.tdm_gather_base<f16, i16> {
    %0 = amdgpu.make_gather_dma_base %arg0[%arg2, %arg3], %arg1[%arg4, %arg5] : memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<f16, i16>
    return %0 : !amdgpu.tdm_gather_base<f16, i16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index) -> !amdgpu.tdm_gather_base<f16, i16>, sym_name = "test_make_gather_dma_base_nop"}> ({
  ^bb0(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "amdgpu.make_gather_dma_base"(%arg0, %arg2, %arg3, %arg1, %arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 2, 1, 2>}> : (memref<64x128xf16, #gpu.address_space<global>>, index, index, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.tdm_gather_base<f16, i16>
    "func.return"(%0) : (!amdgpu.tdm_gather_base<f16, i16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_14 {
            input: r#"func.func @test_swizzle_i32(%arg0 : i32) -> i32 {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : i32
  return %0 : i32
}

func.func @test_swizzle_f32(%arg0 : f32) -> f32 {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f32
  return %0 : f32
}

func.func @test_swizzle_f16(%arg0 : f16) -> f16 {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f16
  return %0 : f16
}

func.func @test_swizzle_2xi32(%arg0 : vector<2xi32>) -> vector<2xi32> {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<2xi32>
  return %0 : vector<2xi32>
}

func.func @test_swizzle_4xf16(%arg0 : vector<4xf16>) -> vector<4xf16> {
  %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<4xf16>
  return %0 : vector<4xf16>
}
"#,
            custom: r#"module {
  func.func @test_swizzle_i32(%arg0: i32) -> i32 {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : i32
    return %0 : i32
  }
  func.func @test_swizzle_f32(%arg0: f32) -> f32 {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f32
    return %0 : f32
  }
  func.func @test_swizzle_f16(%arg0: f16) -> f16 {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : f16
    return %0 : f16
  }
  func.func @test_swizzle_2xi32(%arg0: vector<2xi32>) -> vector<2xi32> {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<2xi32>
    return %0 : vector<2xi32>
  }
  func.func @test_swizzle_4xf16(%arg0: vector<4xf16>) -> vector<4xf16> {
    %0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<4xf16>
    return %0 : vector<4xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "test_swizzle_i32"}> ({
  ^bb0(%arg4: i32):
    %4 = "amdgpu.swizzle_bitmode"(%arg4) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "test_swizzle_f32"}> ({
  ^bb0(%arg3: f32):
    %3 = "amdgpu.swizzle_bitmode"(%arg3) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16) -> f16, sym_name = "test_swizzle_f16"}> ({
  ^bb0(%arg2: f16):
    %2 = "amdgpu.swizzle_bitmode"(%arg2) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (f16) -> f16
    "func.return"(%2) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "test_swizzle_2xi32"}> ({
  ^bb0(%arg1: vector<2xi32>):
    %1 = "amdgpu.swizzle_bitmode"(%arg1) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (vector<2xi32>) -> vector<2xi32>
    "func.return"(%1) : (vector<2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf16>) -> vector<4xf16>, sym_name = "test_swizzle_4xf16"}> ({
  ^bb0(%arg0: vector<4xf16>):
    %0 = "amdgpu.swizzle_bitmode"(%arg0) <{and_mask = 1 : i32, or_mask = 2 : i32, xor_mask = 4 : i32}> : (vector<4xf16>) -> vector<4xf16>
    "func.return"(%0) : (vector<4xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_15 {
            input: r#"func.func @dot_fp8_fp8(%a: vector<4xf8E4M3FN>, %b: vector<4xf8E4M3FN>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32
  func.return %r : f32
}

func.func @dot_fp8_bf8(%a: vector<4xf8E4M3FN>, %b: vector<4xf8E5M2>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32
  func.return %r : f32
}

func.func @dot_bf8_fp8(%a: vector<4xf8E5M2>, %b: vector<4xf8E4M3FN>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32
  func.return %r : f32
}

func.func @dot_bf8_bf8(%a: vector<4xf8E5M2>, %b: vector<4xf8E5M2>, %c: f32) -> f32 {
  %r = amdgpu.dot %a * %b + %c : vector<4xf8E5M2>, vector<4xf8E5M2>, f32
  func.return %r : f32
}
"#,
            custom: r#"module {
  func.func @dot_fp8_fp8(%arg0: vector<4xf8E4M3FN>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32
    return %0 : f32
  }
  func.func @dot_fp8_bf8(%arg0: vector<4xf8E4M3FN>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32
    return %0 : f32
  }
  func.func @dot_bf8_fp8(%arg0: vector<4xf8E5M2>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32
    return %0 : f32
  }
  func.func @dot_bf8_bf8(%arg0: vector<4xf8E5M2>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> f32 {
    %0 = amdgpu.dot %arg0 * %arg1 + %arg2 : vector<4xf8E5M2>, vector<4xf8E5M2>, f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32) -> f32, sym_name = "dot_fp8_fp8"}> ({
  ^bb0(%arg9: vector<4xf8E4M3FN>, %arg10: vector<4xf8E4M3FN>, %arg11: f32):
    %3 = "amdgpu.dot"(%arg9, %arg10, %arg11) : (vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32) -> f32
    "func.return"(%3) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32) -> f32, sym_name = "dot_fp8_bf8"}> ({
  ^bb0(%arg6: vector<4xf8E4M3FN>, %arg7: vector<4xf8E5M2>, %arg8: f32):
    %2 = "amdgpu.dot"(%arg6, %arg7, %arg8) : (vector<4xf8E4M3FN>, vector<4xf8E5M2>, f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32) -> f32, sym_name = "dot_bf8_fp8"}> ({
  ^bb0(%arg3: vector<4xf8E5M2>, %arg4: vector<4xf8E4M3FN>, %arg5: f32):
    %1 = "amdgpu.dot"(%arg3, %arg4, %arg5) : (vector<4xf8E5M2>, vector<4xf8E4M3FN>, f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, vector<4xf8E5M2>, f32) -> f32, sym_name = "dot_bf8_bf8"}> ({
  ^bb0(%arg0: vector<4xf8E5M2>, %arg1: vector<4xf8E5M2>, %arg2: f32):
    %0 = "amdgpu.dot"(%arg0, %arg1, %arg2) : (vector<4xf8E5M2>, vector<4xf8E5M2>, f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_16 {
            input: r#"func.func @glb_prefetch0(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] HT WGP : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}

func.func @glb_prefetch1(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] HT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}

func.func @glb_prefetch2(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] RT DEV speculative : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}

func.func @glb_prefetch3(%src : memref<64x64xf16, #gpu.address_space<global>>, %i : i64, %j : i64) {
  amdgpu.global_prefetch %src[%i, %j] NT_RT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
  func.return
}
"#,
            custom: r#"module {
  func.func @glb_prefetch0(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] HT WGP : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
  func.func @glb_prefetch1(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] HT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
  func.func @glb_prefetch2(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] RT DEV speculative : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
  func.func @glb_prefetch3(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64) {
    amdgpu.global_prefetch %arg0[%arg1, %arg2] NT_RT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch0"}> ({
  ^bb0(%arg9: memref<64x64xf16, #gpu.address_space<global>>, %arg10: i64, %arg11: i64):
    "amdgpu.global_prefetch"(%arg9, %arg10, %arg11) <{cacheScope = #amdgpu<cache_scope WGP>, temporalHint = #amdgpu<load_temporal_hint HT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch1"}> ({
  ^bb0(%arg6: memref<64x64xf16, #gpu.address_space<global>>, %arg7: i64, %arg8: i64):
    "amdgpu.global_prefetch"(%arg6, %arg7, %arg8) <{cacheScope = #amdgpu<cache_scope SE>, speculative, temporalHint = #amdgpu<load_temporal_hint HT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch2"}> ({
  ^bb0(%arg3: memref<64x64xf16, #gpu.address_space<global>>, %arg4: i64, %arg5: i64):
    "amdgpu.global_prefetch"(%arg3, %arg4, %arg5) <{cacheScope = #amdgpu<cache_scope DEV>, speculative, temporalHint = #amdgpu<load_temporal_hint RT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> (), sym_name = "glb_prefetch3"}> ({
  ^bb0(%arg0: memref<64x64xf16, #gpu.address_space<global>>, %arg1: i64, %arg2: i64):
    "amdgpu.global_prefetch"(%arg0, %arg1, %arg2) <{cacheScope = #amdgpu<cache_scope SE>, speculative, temporalHint = #amdgpu<load_temporal_hint NT_RT>}> : (memref<64x64xf16, #gpu.address_space<global>>, i64, i64) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_17 {
            input: r#"func.func @test_permlane_var_i32(%src : i32, %sel : i32) -> i32 {
  %0 = amdgpu.permlane_var %src, %sel : i32
  return %0 : i32
}

func.func @test_permlane_var_cross_i32(%src : i32, %sel : i32) -> i32 {
  %0 = amdgpu.permlane_var %src, %sel { cross = true } : i32
  return %0 : i32
}

func.func @test_permlane_var_f32(%src : f32, %sel : i32) -> f32 {
  %0 = amdgpu.permlane_var %src, %sel : f32
  return %0 : f32
}

func.func @test_permlane_var_f16(%src : f16, %sel : i32) -> f16 {
  %0 = amdgpu.permlane_var %src, %sel : f16
  return %0 : f16
}

func.func @test_permlane_var_cross_f16(%src : f16, %sel : i32) -> f16 {
  %0 = amdgpu.permlane_var %src, %sel { cross = true } : f16
  return %0 : f16
}

func.func @test_permlane_var_4xf16(%src : vector<4xf16>, %sel : i32) -> vector<4xf16> {
  %0 = amdgpu.permlane_var %src, %sel : vector<4xf16>
  return %0 : vector<4xf16>
}

func.func @test_permlane_var_attrs(%src : i32, %sel : i32) -> i32 {
  %0 = amdgpu.permlane_var %src, %sel { cross = true, fetch_inactive = true, bound_ctrl = true } : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @test_permlane_var_i32(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 : i32
    return %0 : i32
  }
  func.func @test_permlane_var_cross_i32(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 {cross = true} : i32
    return %0 : i32
  }
  func.func @test_permlane_var_f32(%arg0: f32, %arg1: i32) -> f32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 : f32
    return %0 : f32
  }
  func.func @test_permlane_var_f16(%arg0: f16, %arg1: i32) -> f16 {
    %0 = amdgpu.permlane_var %arg0, %arg1 : f16
    return %0 : f16
  }
  func.func @test_permlane_var_cross_f16(%arg0: f16, %arg1: i32) -> f16 {
    %0 = amdgpu.permlane_var %arg0, %arg1 {cross = true} : f16
    return %0 : f16
  }
  func.func @test_permlane_var_4xf16(%arg0: vector<4xf16>, %arg1: i32) -> vector<4xf16> {
    %0 = amdgpu.permlane_var %arg0, %arg1 : vector<4xf16>
    return %0 : vector<4xf16>
  }
  func.func @test_permlane_var_attrs(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 {bound_ctrl = true, cross = true, fetch_inactive = true} : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_permlane_var_i32"}> ({
  ^bb0(%arg12: i32, %arg13: i32):
    %6 = "amdgpu.permlane_var"(%arg12, %arg13) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (i32, i32) -> i32
    "func.return"(%6) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_permlane_var_cross_i32"}> ({
  ^bb0(%arg10: i32, %arg11: i32):
    %5 = "amdgpu.permlane_var"(%arg10, %arg11) <{bound_ctrl = false, cross = true, fetch_inactive = false}> : (i32, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "test_permlane_var_f32"}> ({
  ^bb0(%arg8: f32, %arg9: i32):
    %4 = "amdgpu.permlane_var"(%arg8, %arg9) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (f32, i32) -> f32
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16, i32) -> f16, sym_name = "test_permlane_var_f16"}> ({
  ^bb0(%arg6: f16, %arg7: i32):
    %3 = "amdgpu.permlane_var"(%arg6, %arg7) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (f16, i32) -> f16
    "func.return"(%3) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16, i32) -> f16, sym_name = "test_permlane_var_cross_f16"}> ({
  ^bb0(%arg4: f16, %arg5: i32):
    %2 = "amdgpu.permlane_var"(%arg4, %arg5) <{bound_ctrl = false, cross = true, fetch_inactive = false}> : (f16, i32) -> f16
    "func.return"(%2) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf16>, i32) -> vector<4xf16>, sym_name = "test_permlane_var_4xf16"}> ({
  ^bb0(%arg2: vector<4xf16>, %arg3: i32):
    %1 = "amdgpu.permlane_var"(%arg2, %arg3) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (vector<4xf16>, i32) -> vector<4xf16>
    "func.return"(%1) : (vector<4xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_permlane_var_attrs"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "amdgpu.permlane_var"(%arg0, %arg1) <{bound_ctrl = true, cross = true, fetch_inactive = true}> : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_18 {
            input: r#"func.func @test_dpp(%arg0: i32, %arg1: i32) -> i32 {
  %0 = amdgpu.dpp %arg0 %arg1 row_shl ( 0x1 : i32 ) { row_mask = 0xa : i32, bound_ctrl = false } : i32
    return %0 : i32
}

func.func @quad_dpp(%arg0: i32, %arg1: i32) -> i32 {
  %0 = amdgpu.dpp %arg0 %arg1 quad_perm ( [1,0,1,2] ) { row_mask = 0x1 : i32, bank_mask = 0x1 : i32, bound_ctrl = true } : i32
    return %0 : i32
}

func.func @wave_shr_dpp(%arg0: i32, %arg1: i32) -> i32 {
  %0 = amdgpu.dpp %arg0 %arg1 wave_shr { row_mask = 0xa : i32, bank_mask = 0x1 : i32, bound_ctrl = true } : i32
    return %0 : i32
}

func.func @row_half_mirror_update_dpp(%arg0: i32, %arg1: i32) -> i32 {
%0 = amdgpu.dpp %arg0 %arg1 row_half_mirror { bank_mask = 0x1 : i32 } : i32
    return %0 : i32
}

func.func @wave_rol_update_dpp(%arg0: i32, %arg1: i32) -> i32 {
  %0 = amdgpu.dpp %arg0 %arg1 wave_rol { row_mask = 0xa : i32, bank_mask = 0x1 : i32 } : i32
    return %0 : i32
}

func.func @row_bcast_dpp_f32(%arg0: f32, %arg1: f32) -> f32 {
  %0 = amdgpu.dpp %arg0 %arg1 row_bcast_15 { bound_ctrl = true } : f32
    return %0 : f32
}

func.func @test_dpp_f32(%arg0: f32, %arg1: f32) -> f32 {
  %0 = amdgpu.dpp %arg0 %arg1 row_mirror { row_mask = 0x1 : i32, bank_mask = 0x4 : i32, bound_ctrl = true } : f32
    return %0 : f32
}

func.func @quad_perm_update_dpp_f32(%arg0: f32, %arg1: f32) -> f32 {
  %0 = amdgpu.dpp %arg0 %arg1 quad_perm ( [0,2,1,1] ) { bank_mask = 0x1 : i32 } : f32
    return %0 : f32
}

func.func @quad_perm_dpp(%arg0: i64, %arg1: i64) -> i64 {
  %0 = amdgpu.dpp %arg0 %arg1 quad_perm ( [0,2,1,1] ) : i64
    return %0 : i64
}

func.func @row_bcast_dpp(%arg0: f64, %arg1: f64) -> f64 {
  %0 = amdgpu.dpp %arg0 %arg1 row_bcast_31 { row_mask = 0x4 : i32, bank_mask = 0x1 : i32} : f64
    return %0 : f64
}

func.func @test_dpp_f16(%arg0: f16, %arg1: f16) -> f16 {
  %0 = amdgpu.dpp %arg0 %arg1 row_shr ( 0x1 : i32 ){ bank_mask = 0x3 : i32 } : f16
    return %0 : f16
}

func.func @row_shl_dpp_i16(%arg0: i16, %arg1: i16) -> i16 {
  %0 = amdgpu.dpp %arg0 %arg1 row_ror ( 0xa : i32 ) { row_mask = 0xa : i32, bank_mask = 0x1 : i32 } : i16
    return %0 : i16
}

func.func @row_bcast_update_dpp_f16(%arg0: f16, %arg1: f16) -> f16 {
  %0 = amdgpu.dpp %arg0 %arg1 row_bcast_15 { bound_ctrl = true } : f16
    return %0 : f16
}
"#,
            custom: r#"module {
  func.func @test_dpp(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.dpp %arg0 %arg1 row_shl(1 : i32) {row_mask = 10 : i32} : i32
    return %0 : i32
  }
  func.func @quad_dpp(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.dpp %arg0 %arg1 quad_perm([1, 0, 1, 2]) {bank_mask = 1 : i32, bound_ctrl = true, row_mask = 1 : i32} : i32
    return %0 : i32
  }
  func.func @wave_shr_dpp(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.dpp %arg0 %arg1 wave_shr {bank_mask = 1 : i32, bound_ctrl = true, row_mask = 10 : i32} : i32
    return %0 : i32
  }
  func.func @row_half_mirror_update_dpp(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.dpp %arg0 %arg1 row_half_mirror {bank_mask = 1 : i32} : i32
    return %0 : i32
  }
  func.func @wave_rol_update_dpp(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.dpp %arg0 %arg1 wave_rol {bank_mask = 1 : i32, row_mask = 10 : i32} : i32
    return %0 : i32
  }
  func.func @row_bcast_dpp_f32(%arg0: f32, %arg1: f32) -> f32 {
    %0 = amdgpu.dpp %arg0 %arg1 row_bcast_15 {bound_ctrl = true} : f32
    return %0 : f32
  }
  func.func @test_dpp_f32(%arg0: f32, %arg1: f32) -> f32 {
    %0 = amdgpu.dpp %arg0 %arg1 row_mirror {bank_mask = 4 : i32, bound_ctrl = true, row_mask = 1 : i32} : f32
    return %0 : f32
  }
  func.func @quad_perm_update_dpp_f32(%arg0: f32, %arg1: f32) -> f32 {
    %0 = amdgpu.dpp %arg0 %arg1 quad_perm([0, 2, 1, 1]) {bank_mask = 1 : i32} : f32
    return %0 : f32
  }
  func.func @quad_perm_dpp(%arg0: i64, %arg1: i64) -> i64 {
    %0 = amdgpu.dpp %arg0 %arg1 quad_perm([0, 2, 1, 1]) : i64
    return %0 : i64
  }
  func.func @row_bcast_dpp(%arg0: f64, %arg1: f64) -> f64 {
    %0 = amdgpu.dpp %arg0 %arg1 row_bcast_31 {bank_mask = 1 : i32, row_mask = 4 : i32} : f64
    return %0 : f64
  }
  func.func @test_dpp_f16(%arg0: f16, %arg1: f16) -> f16 {
    %0 = amdgpu.dpp %arg0 %arg1 row_shr(1 : i32) {bank_mask = 3 : i32} : f16
    return %0 : f16
  }
  func.func @row_shl_dpp_i16(%arg0: i16, %arg1: i16) -> i16 {
    %0 = amdgpu.dpp %arg0 %arg1 row_ror(10 : i32) {bank_mask = 1 : i32, row_mask = 10 : i32} : i16
    return %0 : i16
  }
  func.func @row_bcast_update_dpp_f16(%arg0: f16, %arg1: f16) -> f16 {
    %0 = amdgpu.dpp %arg0 %arg1 row_bcast_15 {bound_ctrl = true} : f16
    return %0 : f16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_dpp"}> ({
  ^bb0(%arg24: i32, %arg25: i32):
    %12 = "amdgpu.dpp"(%arg24, %arg25) <{bank_mask = 15 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm row_shl>, permArgument = 1 : i32, row_mask = 10 : i32}> : (i32, i32) -> i32
    "func.return"(%12) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "quad_dpp"}> ({
  ^bb0(%arg22: i32, %arg23: i32):
    %11 = "amdgpu.dpp"(%arg22, %arg23) <{bank_mask = 1 : i32, bound_ctrl = true, kind = #amdgpu<dpp_perm quad_perm>, permArgument = [1, 0, 1, 2], row_mask = 1 : i32}> : (i32, i32) -> i32
    "func.return"(%11) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "wave_shr_dpp"}> ({
  ^bb0(%arg20: i32, %arg21: i32):
    %10 = "amdgpu.dpp"(%arg20, %arg21) <{bank_mask = 1 : i32, bound_ctrl = true, kind = #amdgpu<dpp_perm wave_shr>, row_mask = 10 : i32}> : (i32, i32) -> i32
    "func.return"(%10) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "row_half_mirror_update_dpp"}> ({
  ^bb0(%arg18: i32, %arg19: i32):
    %9 = "amdgpu.dpp"(%arg18, %arg19) <{bank_mask = 1 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm row_half_mirror>, row_mask = 15 : i32}> : (i32, i32) -> i32
    "func.return"(%9) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "wave_rol_update_dpp"}> ({
  ^bb0(%arg16: i32, %arg17: i32):
    %8 = "amdgpu.dpp"(%arg16, %arg17) <{bank_mask = 1 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm wave_rol>, row_mask = 10 : i32}> : (i32, i32) -> i32
    "func.return"(%8) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "row_bcast_dpp_f32"}> ({
  ^bb0(%arg14: f32, %arg15: f32):
    %7 = "amdgpu.dpp"(%arg14, %arg15) <{bank_mask = 15 : i32, bound_ctrl = true, kind = #amdgpu<dpp_perm row_bcast_15>, row_mask = 15 : i32}> : (f32, f32) -> f32
    "func.return"(%7) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "test_dpp_f32"}> ({
  ^bb0(%arg12: f32, %arg13: f32):
    %6 = "amdgpu.dpp"(%arg12, %arg13) <{bank_mask = 4 : i32, bound_ctrl = true, kind = #amdgpu<dpp_perm row_mirror>, row_mask = 1 : i32}> : (f32, f32) -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "quad_perm_update_dpp_f32"}> ({
  ^bb0(%arg10: f32, %arg11: f32):
    %5 = "amdgpu.dpp"(%arg10, %arg11) <{bank_mask = 1 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm quad_perm>, permArgument = [0, 2, 1, 1], row_mask = 15 : i32}> : (f32, f32) -> f32
    "func.return"(%5) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "quad_perm_dpp"}> ({
  ^bb0(%arg8: i64, %arg9: i64):
    %4 = "amdgpu.dpp"(%arg8, %arg9) <{bank_mask = 15 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm quad_perm>, permArgument = [0, 2, 1, 1], row_mask = 15 : i32}> : (i64, i64) -> i64
    "func.return"(%4) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64, f64) -> f64, sym_name = "row_bcast_dpp"}> ({
  ^bb0(%arg6: f64, %arg7: f64):
    %3 = "amdgpu.dpp"(%arg6, %arg7) <{bank_mask = 1 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm row_bcast_31>, row_mask = 4 : i32}> : (f64, f64) -> f64
    "func.return"(%3) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16, f16) -> f16, sym_name = "test_dpp_f16"}> ({
  ^bb0(%arg4: f16, %arg5: f16):
    %2 = "amdgpu.dpp"(%arg4, %arg5) <{bank_mask = 3 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm row_shr>, permArgument = 1 : i32, row_mask = 15 : i32}> : (f16, f16) -> f16
    "func.return"(%2) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16, i16) -> i16, sym_name = "row_shl_dpp_i16"}> ({
  ^bb0(%arg2: i16, %arg3: i16):
    %1 = "amdgpu.dpp"(%arg2, %arg3) <{bank_mask = 1 : i32, bound_ctrl = false, kind = #amdgpu<dpp_perm row_ror>, permArgument = 10 : i32, row_mask = 10 : i32}> : (i16, i16) -> i16
    "func.return"(%1) : (i16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16, f16) -> f16, sym_name = "row_bcast_update_dpp_f16"}> ({
  ^bb0(%arg0: f16, %arg1: f16):
    %0 = "amdgpu.dpp"(%arg0, %arg1) <{bank_mask = 15 : i32, bound_ctrl = true, kind = #amdgpu<dpp_perm row_bcast_15>, row_mask = 15 : i32}> : (f16, f16) -> f16
    "func.return"(%0) : (f16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_19 {
            input: r#"func.func @rocdl.swmmac(
  %v64i8 : vector<64xi8>, %v64f8 : vector<64xf8E4M3FN>, %v64bf8 : vector<64xf8E5M2>,
  %v32f16 : vector<32xf16>, %v32bf16 : vector<32xbf16>, %v32i8 : vector<32xi8>, %v32i4 : vector<32xi4>, %v32f8 : vector<32xf8E4M3FN>, %v32bf8 : vector<32xf8E5M2>,
  %v16f16 : vector<16xf16>, %v16bf16 : vector<16xbf16>, %v16f8 : vector<16xf8E4M3FN>, %v16bf8 : vector<16xf8E5M2>,
  %v8f32 : vector<8xf32>, %v8i32 : vector<8xi32>, %v8f16 : vector<8xf16>, %v8bf16 : vector<8xbf16>, %v8i8 : vector<8xi8>, %v8i4 : vector<8xi4>,
  %idx : vector<4xi8>) {

  %w32_11 = amdgpu.sparse_wmma 16x16x64 %v16f16 * %v32f16 + %v8f32 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xf16>, vector<32xf16>, vector<8xf32>

  %w32_12 = amdgpu.sparse_wmma 16x16x64 %v16bf16 * %v32bf16 + %v8f32 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xbf16>, vector<32xbf16>, vector<8xf32>

  %w32_13 = amdgpu.sparse_wmma 16x16x64 %v16f16 * %v32f16 + %v8f16 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xf16>, vector<32xf16>, vector<8xf16>

  %w32_14 = amdgpu.sparse_wmma 16x16x64 %v16bf16 * %v32bf16 + %v8bf16 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB} : vector<16xbf16>, vector<32xbf16>, vector<8xbf16>
 
  %w32_16 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64f8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>

  %w32_17 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64bf8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>

  %w32_18 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64f8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>

  %w32_19 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64bf8 + %v8f32 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>

  %w32_20 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64f8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>

  %w32_21 = amdgpu.sparse_wmma 16x16x128 %v32f8 * %v64bf8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>

  %w32_22 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64f8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>

  %w32_23 = amdgpu.sparse_wmma 16x16x128 %v32bf8 * %v64bf8 + %v8f16 sparse(%idx : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>

  %w32_24 = amdgpu.sparse_wmma 16x16x128 %v32i8 * %v64i8 + %v8i32 sparse(%idx : vector<4xi8>) {unsignedA, unsignedB, reuseA, reuseB, clamp} : vector<32xi8>, vector<64xi8>, vector<8xi32>
  func.return
}
"#,
            custom: r#"module {
  func.func @rocdl.swmmac(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>) {
    %0 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf32>
    %1 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xf32>
    %2 = amdgpu.sparse_wmma 16x16x64 %arg9 * %arg3 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xf16>, vector<32xf16>, vector<8xf16>
    %3 = amdgpu.sparse_wmma 16x16x64 %arg10 * %arg4 + %arg16 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB, unsignedA, unsignedB} : vector<16xbf16>, vector<32xbf16>, vector<8xbf16>
    %4 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>
    %5 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>
    %6 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>
    %7 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg13 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>
    %8 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>
    %9 = amdgpu.sparse_wmma 16x16x128 %arg7 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>
    %10 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg1 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>
    %11 = amdgpu.sparse_wmma 16x16x128 %arg8 * %arg2 + %arg15 sparse(%arg19 : vector<4xi8>) {reuseA, reuseB} : vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>
    %12 = amdgpu.sparse_wmma 16x16x128 %arg5 * %arg0 + %arg14 sparse(%arg19 : vector<4xi8>) {clamp, reuseA, reuseB, unsignedA, unsignedB} : vector<32xi8>, vector<64xi8>, vector<8xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<64xi8>, vector<64xf8E4M3FN>, vector<64xf8E5M2>, vector<32xf16>, vector<32xbf16>, vector<32xi8>, vector<32xi4>, vector<32xf8E4M3FN>, vector<32xf8E5M2>, vector<16xf16>, vector<16xbf16>, vector<16xf8E4M3FN>, vector<16xf8E5M2>, vector<8xf32>, vector<8xi32>, vector<8xf16>, vector<8xbf16>, vector<8xi8>, vector<8xi4>, vector<4xi8>) -> (), sym_name = "rocdl.swmmac"}> ({
  ^bb0(%arg0: vector<64xi8>, %arg1: vector<64xf8E4M3FN>, %arg2: vector<64xf8E5M2>, %arg3: vector<32xf16>, %arg4: vector<32xbf16>, %arg5: vector<32xi8>, %arg6: vector<32xi4>, %arg7: vector<32xf8E4M3FN>, %arg8: vector<32xf8E5M2>, %arg9: vector<16xf16>, %arg10: vector<16xbf16>, %arg11: vector<16xf8E4M3FN>, %arg12: vector<16xf8E5M2>, %arg13: vector<8xf32>, %arg14: vector<8xi32>, %arg15: vector<8xf16>, %arg16: vector<8xbf16>, %arg17: vector<8xi8>, %arg18: vector<8xi4>, %arg19: vector<4xi8>):
    %0 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %1 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg13, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %2 = "amdgpu.sparse_wmma"(%arg9, %arg3, %arg15, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xf16>, vector<32xf16>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %3 = "amdgpu.sparse_wmma"(%arg10, %arg4, %arg16, %arg19) <{k = 64 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<16xbf16>, vector<32xbf16>, vector<8xbf16>, vector<4xi8>) -> vector<8xbf16>
    %4 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %5 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %6 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %7 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg13, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf32>, vector<4xi8>) -> vector<8xf32>
    %8 = "amdgpu.sparse_wmma"(%arg7, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %9 = "amdgpu.sparse_wmma"(%arg7, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E4M3FN>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %10 = "amdgpu.sparse_wmma"(%arg8, %arg1, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E4M3FN>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %11 = "amdgpu.sparse_wmma"(%arg8, %arg2, %arg15, %arg19) <{k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB}> : (vector<32xf8E5M2>, vector<64xf8E5M2>, vector<8xf16>, vector<4xi8>) -> vector<8xf16>
    %12 = "amdgpu.sparse_wmma"(%arg5, %arg0, %arg14, %arg19) <{clamp, k = 128 : i32, m = 16 : i32, n = 16 : i32, reuseA, reuseB, unsignedA, unsignedB}> : (vector<32xi8>, vector<64xi8>, vector<8xi32>, vector<4xi8>) -> vector<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_20 {
            input: r#"func.func @sparse_mfma_to_rocdl(%arg0 : vector<4xf16>, %arg1 : vector<8xf16>,
                                %arg2 : vector<4xf32>, %arg3 : vector<16xf32>,
                                %arg4 : vector<4xbf16>, %arg5 : vector<8xbf16>,
                                %arg6 : vector<8xi8>, %arg7 : vector<16xi8>,
                                %arg8 : vector<4xi32>, %arg9 : vector<16xi32>,
                                %arg10 : vector<8xf8E4M3FNUZ>, %arg11 : vector<8xf8E5M2FNUZ>,
                                %arg12 : vector<16xf8E4M3FNUZ>, %arg13 : vector<16xf8E5M2FNUZ>,
                                %arg14 : vector<4xi8>, %arg15 : vector<2xi16>) {
  amdgpu.sparse_mfma 16x16x32 %arg0 * %arg1 + %arg2 sparse(%arg14 : vector<4xi8>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<4xf16>, vector<8xf16>, vector<4xf32>

  amdgpu.sparse_mfma 16x16x32 %arg4 * %arg5 + %arg2 sparse(%arg14 : vector<4xi8>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<4xbf16>, vector<8xbf16>, vector<4xf32>

  amdgpu.sparse_mfma 32x32x16 %arg0 * %arg1 + %arg3 sparse(%arg14 : vector<4xi8>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<4xf16>, vector<8xf16>, vector<16xf32>

  amdgpu.sparse_mfma 32x32x16 %arg4 * %arg5 + %arg3 sparse(%arg14 : vector<4xi8>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<4xbf16>, vector<8xbf16>, vector<16xf32>

  amdgpu.sparse_mfma 16x16x64 %arg6 * %arg7 + %arg8 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xi8>, vector<16xi8>, vector<4xi32>

  amdgpu.sparse_mfma 16x16x64 %arg10 * %arg12 + %arg2 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>

  amdgpu.sparse_mfma 16x16x64 %arg11 * %arg13 + %arg2 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E5M2FNUZ>, vector<16xf8E5M2FNUZ>, vector<4xf32>

  amdgpu.sparse_mfma 16x16x64 %arg10 * %arg13 + %arg2 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E4M3FNUZ>, vector<16xf8E5M2FNUZ>, vector<4xf32>

  amdgpu.sparse_mfma 16x16x64 %arg11 * %arg12 + %arg2 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E5M2FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>

  amdgpu.sparse_mfma 32x32x32 %arg6 * %arg7 + %arg9 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xi8>, vector<16xi8>, vector<16xi32>

  amdgpu.sparse_mfma 32x32x32 %arg10 * %arg12 + %arg3 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<16xf32>

  amdgpu.sparse_mfma 32x32x32 %arg11 * %arg13 + %arg3 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E5M2FNUZ>, vector<16xf8E5M2FNUZ>, vector<16xf32>

  amdgpu.sparse_mfma 32x32x32 %arg10 * %arg13 + %arg3 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E4M3FNUZ>, vector<16xf8E5M2FNUZ>, vector<16xf32>

  amdgpu.sparse_mfma 32x32x32 %arg11 * %arg12 + %arg3 sparse(%arg15 : vector<2xi16>) { abid = 0 : i32, cbsz = 0 : i32 } : vector<8xf8E5M2FNUZ>, vector<16xf8E4M3FNUZ>, vector<16xf32>

  func.return
}
"#,
            custom: r#"module {
  func.func @sparse_mfma_to_rocdl(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: vector<16xf32>, %arg4: vector<4xbf16>, %arg5: vector<8xbf16>, %arg6: vector<8xi8>, %arg7: vector<16xi8>, %arg8: vector<4xi32>, %arg9: vector<16xi32>, %arg10: vector<8xf8E4M3FNUZ>, %arg11: vector<8xf8E5M2FNUZ>, %arg12: vector<16xf8E4M3FNUZ>, %arg13: vector<16xf8E5M2FNUZ>, %arg14: vector<4xi8>, %arg15: vector<2xi16>) {
    %0 = amdgpu.sparse_mfma 16x16x32 %arg0 * %arg1 + %arg2 sparse(%arg14 : vector<4xi8>) : vector<4xf16>, vector<8xf16>, vector<4xf32>
    %1 = amdgpu.sparse_mfma 16x16x32 %arg4 * %arg5 + %arg2 sparse(%arg14 : vector<4xi8>) : vector<4xbf16>, vector<8xbf16>, vector<4xf32>
    %2 = amdgpu.sparse_mfma 32x32x16 %arg0 * %arg1 + %arg3 sparse(%arg14 : vector<4xi8>) : vector<4xf16>, vector<8xf16>, vector<16xf32>
    %3 = amdgpu.sparse_mfma 32x32x16 %arg4 * %arg5 + %arg3 sparse(%arg14 : vector<4xi8>) : vector<4xbf16>, vector<8xbf16>, vector<16xf32>
    %4 = amdgpu.sparse_mfma 16x16x64 %arg6 * %arg7 + %arg8 sparse(%arg15 : vector<2xi16>) : vector<8xi8>, vector<16xi8>, vector<4xi32>
    %5 = amdgpu.sparse_mfma 16x16x64 %arg10 * %arg12 + %arg2 sparse(%arg15 : vector<2xi16>) : vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>
    %6 = amdgpu.sparse_mfma 16x16x64 %arg11 * %arg13 + %arg2 sparse(%arg15 : vector<2xi16>) : vector<8xf8E5M2FNUZ>, vector<16xf8E5M2FNUZ>, vector<4xf32>
    %7 = amdgpu.sparse_mfma 16x16x64 %arg10 * %arg13 + %arg2 sparse(%arg15 : vector<2xi16>) : vector<8xf8E4M3FNUZ>, vector<16xf8E5M2FNUZ>, vector<4xf32>
    %8 = amdgpu.sparse_mfma 16x16x64 %arg11 * %arg12 + %arg2 sparse(%arg15 : vector<2xi16>) : vector<8xf8E5M2FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>
    %9 = amdgpu.sparse_mfma 32x32x32 %arg6 * %arg7 + %arg9 sparse(%arg15 : vector<2xi16>) : vector<8xi8>, vector<16xi8>, vector<16xi32>
    %10 = amdgpu.sparse_mfma 32x32x32 %arg10 * %arg12 + %arg3 sparse(%arg15 : vector<2xi16>) : vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<16xf32>
    %11 = amdgpu.sparse_mfma 32x32x32 %arg11 * %arg13 + %arg3 sparse(%arg15 : vector<2xi16>) : vector<8xf8E5M2FNUZ>, vector<16xf8E5M2FNUZ>, vector<16xf32>
    %12 = amdgpu.sparse_mfma 32x32x32 %arg10 * %arg13 + %arg3 sparse(%arg15 : vector<2xi16>) : vector<8xf8E4M3FNUZ>, vector<16xf8E5M2FNUZ>, vector<16xf32>
    %13 = amdgpu.sparse_mfma 32x32x32 %arg11 * %arg12 + %arg3 sparse(%arg15 : vector<2xi16>) : vector<8xf8E5M2FNUZ>, vector<16xf8E4M3FNUZ>, vector<16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<16xf32>, vector<4xbf16>, vector<8xbf16>, vector<8xi8>, vector<16xi8>, vector<4xi32>, vector<16xi32>, vector<8xf8E4M3FNUZ>, vector<8xf8E5M2FNUZ>, vector<16xf8E4M3FNUZ>, vector<16xf8E5M2FNUZ>, vector<4xi8>, vector<2xi16>) -> (), sym_name = "sparse_mfma_to_rocdl"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<8xf16>, %arg2: vector<4xf32>, %arg3: vector<16xf32>, %arg4: vector<4xbf16>, %arg5: vector<8xbf16>, %arg6: vector<8xi8>, %arg7: vector<16xi8>, %arg8: vector<4xi32>, %arg9: vector<16xi32>, %arg10: vector<8xf8E4M3FNUZ>, %arg11: vector<8xf8E5M2FNUZ>, %arg12: vector<16xf8E4M3FNUZ>, %arg13: vector<16xf8E5M2FNUZ>, %arg14: vector<4xi8>, %arg15: vector<2xi16>):
    %0 = "amdgpu.sparse_mfma"(%arg0, %arg1, %arg2, %arg14) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 16 : i32, n = 16 : i32}> : (vector<4xf16>, vector<8xf16>, vector<4xf32>, vector<4xi8>) -> vector<4xf32>
    %1 = "amdgpu.sparse_mfma"(%arg4, %arg5, %arg2, %arg14) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 16 : i32, n = 16 : i32}> : (vector<4xbf16>, vector<8xbf16>, vector<4xf32>, vector<4xi8>) -> vector<4xf32>
    %2 = "amdgpu.sparse_mfma"(%arg0, %arg1, %arg3, %arg14) <{abid = 0 : i32, cbsz = 0 : i32, k = 16 : i32, m = 32 : i32, n = 32 : i32}> : (vector<4xf16>, vector<8xf16>, vector<16xf32>, vector<4xi8>) -> vector<16xf32>
    %3 = "amdgpu.sparse_mfma"(%arg4, %arg5, %arg3, %arg14) <{abid = 0 : i32, cbsz = 0 : i32, k = 16 : i32, m = 32 : i32, n = 32 : i32}> : (vector<4xbf16>, vector<8xbf16>, vector<16xf32>, vector<4xi8>) -> vector<16xf32>
    %4 = "amdgpu.sparse_mfma"(%arg6, %arg7, %arg8, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 64 : i32, m = 16 : i32, n = 16 : i32}> : (vector<8xi8>, vector<16xi8>, vector<4xi32>, vector<2xi16>) -> vector<4xi32>
    %5 = "amdgpu.sparse_mfma"(%arg10, %arg12, %arg2, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 64 : i32, m = 16 : i32, n = 16 : i32}> : (vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>, vector<2xi16>) -> vector<4xf32>
    %6 = "amdgpu.sparse_mfma"(%arg11, %arg13, %arg2, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 64 : i32, m = 16 : i32, n = 16 : i32}> : (vector<8xf8E5M2FNUZ>, vector<16xf8E5M2FNUZ>, vector<4xf32>, vector<2xi16>) -> vector<4xf32>
    %7 = "amdgpu.sparse_mfma"(%arg10, %arg13, %arg2, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 64 : i32, m = 16 : i32, n = 16 : i32}> : (vector<8xf8E4M3FNUZ>, vector<16xf8E5M2FNUZ>, vector<4xf32>, vector<2xi16>) -> vector<4xf32>
    %8 = "amdgpu.sparse_mfma"(%arg11, %arg12, %arg2, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 64 : i32, m = 16 : i32, n = 16 : i32}> : (vector<8xf8E5M2FNUZ>, vector<16xf8E4M3FNUZ>, vector<4xf32>, vector<2xi16>) -> vector<4xf32>
    %9 = "amdgpu.sparse_mfma"(%arg6, %arg7, %arg9, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 32 : i32, n = 32 : i32}> : (vector<8xi8>, vector<16xi8>, vector<16xi32>, vector<2xi16>) -> vector<16xi32>
    %10 = "amdgpu.sparse_mfma"(%arg10, %arg12, %arg3, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 32 : i32, n = 32 : i32}> : (vector<8xf8E4M3FNUZ>, vector<16xf8E4M3FNUZ>, vector<16xf32>, vector<2xi16>) -> vector<16xf32>
    %11 = "amdgpu.sparse_mfma"(%arg11, %arg13, %arg3, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 32 : i32, n = 32 : i32}> : (vector<8xf8E5M2FNUZ>, vector<16xf8E5M2FNUZ>, vector<16xf32>, vector<2xi16>) -> vector<16xf32>
    %12 = "amdgpu.sparse_mfma"(%arg10, %arg13, %arg3, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 32 : i32, n = 32 : i32}> : (vector<8xf8E4M3FNUZ>, vector<16xf8E5M2FNUZ>, vector<16xf32>, vector<2xi16>) -> vector<16xf32>
    %13 = "amdgpu.sparse_mfma"(%arg11, %arg12, %arg3, %arg15) <{abid = 0 : i32, cbsz = 0 : i32, k = 32 : i32, m = 32 : i32, n = 32 : i32}> : (vector<8xf8E5M2FNUZ>, vector<16xf8E4M3FNUZ>, vector<16xf32>, vector<2xi16>) -> vector<16xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_21 {
            input: r#"func.func @scaled_ext_full_f8e4m3_f32(%v: vector<4xf8E4M3FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf8E4M3FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_full_f8e4m3_f16(%v: vector<4xf8E4M3FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf8E4M3FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_full_f8e4m3_bf16(%v: vector<4xf8E4M3FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf8E4M3FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_half_f8e4m3_f32(%v: vector<2xf8E4M3FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E4M3FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_half_f8e4m3_f16(%v: vector<2xf8E4M3FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E4M3FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_half_f8e4m3_bf16(%v: vector<2xf8E4M3FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E4M3FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_scalar_f8e4m3_f32(%v: vector<2xf8E4M3FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E4M3FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_scalar_f8e4m3_f16(%v: vector<2xf8E4M3FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E4M3FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_scalar_f8e4m3_bf16(%v: vector<2xf8E4M3FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E4M3FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_full_f8e5m2_f32(%v: vector<4xf8E5M2>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf8E5M2> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_full_f8e5m2_f16(%v: vector<4xf8E5M2>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf8E5M2> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_full_f8e5m2_bf16(%v: vector<4xf8E5M2>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf8E5M2> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_half_f8e5m2_f32(%v: vector<2xf8E5M2>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E5M2> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_half_f8e5m2_f16(%v: vector<2xf8E5M2>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E5M2> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_half_f8e5m2_bf16(%v: vector<2xf8E5M2>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E5M2> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_scalar_f8e5m2_f32(%v: vector<2xf8E5M2>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E5M2> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_scalar_f8e5m2_f16(%v: vector<2xf8E5M2>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E5M2> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_scalar_f8e5m2_bf16(%v: vector<2xf8E5M2>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf8E5M2> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_full_f4e2m1_f32(%v: vector<8xf4E2M1FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<8xf4E2M1FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_full_f4e2m1_f16(%v: vector<8xf4E2M1FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<8xf4E2M1FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_full_f4e2m1_bf16(%v: vector<8xf4E2M1FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<8xf4E2M1FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_half_f4e2m1_f32(%v: vector<8xf4E2M1FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<8xf4E2M1FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_half_f4e2m1_f16(%v: vector<4xf4E2M1FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf4E2M1FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_half_f4e2m1_bf16(%v: vector<4xf4E2M1FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<4xf4E2M1FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_scalar_f4e2m1_f32(%v: vector<2xf4E2M1FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf4E2M1FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_scalar_f4e2m1_f16(%v: vector<2xf4E2M1FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf4E2M1FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_scalar_f4e2m1_bf16(%v: vector<2xf4E2M1FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<2xf4E2M1FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_one_f8e4m3_f32(%v: vector<1xf8E4M3FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf8E4M3FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_one_f8e4m3_f16(%v: vector<1xf8E4M3FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf8E4M3FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_one_f8e4m3_bf16(%v: vector<1xf8E4M3FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf8E4M3FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_one_f8e5m2_f32(%v: vector<1xf8E5M2>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf8E5M2> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_one_f8e5m2_f16(%v: vector<1xf8E5M2>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf8E5M2> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_one_f8e5m2_bf16(%v: vector<1xf8E5M2>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf8E5M2> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}

func.func @scaled_ext_one_f4e2m1_f32(%v: vector<1xf4E2M1FN>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf4E2M1FN> to vector<2xf32>
  func.return %ret : vector<2xf32>
}

func.func @scaled_ext_one_f4e2m1_f16(%v: vector<1xf4E2M1FN>, %scale: f32) -> vector<2xf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf4E2M1FN> to vector<2xf16>
  func.return %ret : vector<2xf16>
}

func.func @scaled_ext_one_f4e2m1_bf16(%v: vector<1xf4E2M1FN>, %scale: f32) -> vector<2xbf16> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf4E2M1FN> to vector<2xbf16>
  func.return %ret : vector<2xbf16>
}
"#,
            custom: r#"module {
  func.func @scaled_ext_full_f8e4m3_f32(%arg0: vector<4xf8E4M3FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf8E4M3FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_full_f8e4m3_f16(%arg0: vector<4xf8E4M3FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf8E4M3FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_full_f8e4m3_bf16(%arg0: vector<4xf8E4M3FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf8E4M3FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_half_f8e4m3_f32(%arg0: vector<2xf8E4M3FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E4M3FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_half_f8e4m3_f16(%arg0: vector<2xf8E4M3FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E4M3FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_half_f8e4m3_bf16(%arg0: vector<2xf8E4M3FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E4M3FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_scalar_f8e4m3_f32(%arg0: vector<2xf8E4M3FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E4M3FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_scalar_f8e4m3_f16(%arg0: vector<2xf8E4M3FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E4M3FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_scalar_f8e4m3_bf16(%arg0: vector<2xf8E4M3FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E4M3FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_full_f8e5m2_f32(%arg0: vector<4xf8E5M2>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf8E5M2> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_full_f8e5m2_f16(%arg0: vector<4xf8E5M2>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf8E5M2> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_full_f8e5m2_bf16(%arg0: vector<4xf8E5M2>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf8E5M2> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_half_f8e5m2_f32(%arg0: vector<2xf8E5M2>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E5M2> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_half_f8e5m2_f16(%arg0: vector<2xf8E5M2>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E5M2> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_half_f8e5m2_bf16(%arg0: vector<2xf8E5M2>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E5M2> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_scalar_f8e5m2_f32(%arg0: vector<2xf8E5M2>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E5M2> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_scalar_f8e5m2_f16(%arg0: vector<2xf8E5M2>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E5M2> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_scalar_f8e5m2_bf16(%arg0: vector<2xf8E5M2>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf8E5M2> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_full_f4e2m1_f32(%arg0: vector<8xf4E2M1FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<8xf4E2M1FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_full_f4e2m1_f16(%arg0: vector<8xf4E2M1FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<8xf4E2M1FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_full_f4e2m1_bf16(%arg0: vector<8xf4E2M1FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<8xf4E2M1FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_half_f4e2m1_f32(%arg0: vector<8xf4E2M1FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<8xf4E2M1FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_half_f4e2m1_f16(%arg0: vector<4xf4E2M1FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf4E2M1FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_half_f4e2m1_bf16(%arg0: vector<4xf4E2M1FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<4xf4E2M1FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_scalar_f4e2m1_f32(%arg0: vector<2xf4E2M1FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf4E2M1FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_scalar_f4e2m1_f16(%arg0: vector<2xf4E2M1FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf4E2M1FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_scalar_f4e2m1_bf16(%arg0: vector<2xf4E2M1FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<2xf4E2M1FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_one_f8e4m3_f32(%arg0: vector<1xf8E4M3FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf8E4M3FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_one_f8e4m3_f16(%arg0: vector<1xf8E4M3FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf8E4M3FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_one_f8e4m3_bf16(%arg0: vector<1xf8E4M3FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf8E4M3FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_one_f8e5m2_f32(%arg0: vector<1xf8E5M2>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf8E5M2> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_one_f8e5m2_f16(%arg0: vector<1xf8E5M2>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf8E5M2> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_one_f8e5m2_bf16(%arg0: vector<1xf8E5M2>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf8E5M2> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
  func.func @scaled_ext_one_f4e2m1_f32(%arg0: vector<1xf4E2M1FN>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf4E2M1FN> to vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @scaled_ext_one_f4e2m1_f16(%arg0: vector<1xf4E2M1FN>, %arg1: f32) -> vector<2xf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf4E2M1FN> to vector<2xf16>
    return %0 : vector<2xf16>
  }
  func.func @scaled_ext_one_f4e2m1_bf16(%arg0: vector<1xf4E2M1FN>, %arg1: f32) -> vector<2xbf16> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf4E2M1FN> to vector<2xbf16>
    return %0 : vector<2xbf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_full_f8e4m3_f32"}> ({
  ^bb0(%arg70: vector<4xf8E4M3FN>, %arg71: f32):
    %35 = "amdgpu.scaled_ext_packed"(%arg70, %arg71) <{index = 0 : i32}> : (vector<4xf8E4M3FN>, f32) -> vector<2xf32>
    "func.return"(%35) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_full_f8e4m3_f16"}> ({
  ^bb0(%arg68: vector<4xf8E4M3FN>, %arg69: f32):
    %34 = "amdgpu.scaled_ext_packed"(%arg68, %arg69) <{index = 0 : i32}> : (vector<4xf8E4M3FN>, f32) -> vector<2xf16>
    "func.return"(%34) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_full_f8e4m3_bf16"}> ({
  ^bb0(%arg66: vector<4xf8E4M3FN>, %arg67: f32):
    %33 = "amdgpu.scaled_ext_packed"(%arg66, %arg67) <{index = 0 : i32}> : (vector<4xf8E4M3FN>, f32) -> vector<2xbf16>
    "func.return"(%33) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_half_f8e4m3_f32"}> ({
  ^bb0(%arg64: vector<2xf8E4M3FN>, %arg65: f32):
    %32 = "amdgpu.scaled_ext_packed"(%arg64, %arg65) <{index = 0 : i32}> : (vector<2xf8E4M3FN>, f32) -> vector<2xf32>
    "func.return"(%32) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_half_f8e4m3_f16"}> ({
  ^bb0(%arg62: vector<2xf8E4M3FN>, %arg63: f32):
    %31 = "amdgpu.scaled_ext_packed"(%arg62, %arg63) <{index = 0 : i32}> : (vector<2xf8E4M3FN>, f32) -> vector<2xf16>
    "func.return"(%31) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_half_f8e4m3_bf16"}> ({
  ^bb0(%arg60: vector<2xf8E4M3FN>, %arg61: f32):
    %30 = "amdgpu.scaled_ext_packed"(%arg60, %arg61) <{index = 0 : i32}> : (vector<2xf8E4M3FN>, f32) -> vector<2xbf16>
    "func.return"(%30) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_scalar_f8e4m3_f32"}> ({
  ^bb0(%arg58: vector<2xf8E4M3FN>, %arg59: f32):
    %29 = "amdgpu.scaled_ext_packed"(%arg58, %arg59) <{index = 0 : i32}> : (vector<2xf8E4M3FN>, f32) -> vector<2xf32>
    "func.return"(%29) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_scalar_f8e4m3_f16"}> ({
  ^bb0(%arg56: vector<2xf8E4M3FN>, %arg57: f32):
    %28 = "amdgpu.scaled_ext_packed"(%arg56, %arg57) <{index = 0 : i32}> : (vector<2xf8E4M3FN>, f32) -> vector<2xf16>
    "func.return"(%28) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E4M3FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_scalar_f8e4m3_bf16"}> ({
  ^bb0(%arg54: vector<2xf8E4M3FN>, %arg55: f32):
    %27 = "amdgpu.scaled_ext_packed"(%arg54, %arg55) <{index = 0 : i32}> : (vector<2xf8E4M3FN>, f32) -> vector<2xbf16>
    "func.return"(%27) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, f32) -> vector<2xf32>, sym_name = "scaled_ext_full_f8e5m2_f32"}> ({
  ^bb0(%arg52: vector<4xf8E5M2>, %arg53: f32):
    %26 = "amdgpu.scaled_ext_packed"(%arg52, %arg53) <{index = 0 : i32}> : (vector<4xf8E5M2>, f32) -> vector<2xf32>
    "func.return"(%26) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, f32) -> vector<2xf16>, sym_name = "scaled_ext_full_f8e5m2_f16"}> ({
  ^bb0(%arg50: vector<4xf8E5M2>, %arg51: f32):
    %25 = "amdgpu.scaled_ext_packed"(%arg50, %arg51) <{index = 0 : i32}> : (vector<4xf8E5M2>, f32) -> vector<2xf16>
    "func.return"(%25) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_full_f8e5m2_bf16"}> ({
  ^bb0(%arg48: vector<4xf8E5M2>, %arg49: f32):
    %24 = "amdgpu.scaled_ext_packed"(%arg48, %arg49) <{index = 0 : i32}> : (vector<4xf8E5M2>, f32) -> vector<2xbf16>
    "func.return"(%24) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E5M2>, f32) -> vector<2xf32>, sym_name = "scaled_ext_half_f8e5m2_f32"}> ({
  ^bb0(%arg46: vector<2xf8E5M2>, %arg47: f32):
    %23 = "amdgpu.scaled_ext_packed"(%arg46, %arg47) <{index = 0 : i32}> : (vector<2xf8E5M2>, f32) -> vector<2xf32>
    "func.return"(%23) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E5M2>, f32) -> vector<2xf16>, sym_name = "scaled_ext_half_f8e5m2_f16"}> ({
  ^bb0(%arg44: vector<2xf8E5M2>, %arg45: f32):
    %22 = "amdgpu.scaled_ext_packed"(%arg44, %arg45) <{index = 0 : i32}> : (vector<2xf8E5M2>, f32) -> vector<2xf16>
    "func.return"(%22) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E5M2>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_half_f8e5m2_bf16"}> ({
  ^bb0(%arg42: vector<2xf8E5M2>, %arg43: f32):
    %21 = "amdgpu.scaled_ext_packed"(%arg42, %arg43) <{index = 0 : i32}> : (vector<2xf8E5M2>, f32) -> vector<2xbf16>
    "func.return"(%21) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E5M2>, f32) -> vector<2xf32>, sym_name = "scaled_ext_scalar_f8e5m2_f32"}> ({
  ^bb0(%arg40: vector<2xf8E5M2>, %arg41: f32):
    %20 = "amdgpu.scaled_ext_packed"(%arg40, %arg41) <{index = 0 : i32}> : (vector<2xf8E5M2>, f32) -> vector<2xf32>
    "func.return"(%20) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E5M2>, f32) -> vector<2xf16>, sym_name = "scaled_ext_scalar_f8e5m2_f16"}> ({
  ^bb0(%arg38: vector<2xf8E5M2>, %arg39: f32):
    %19 = "amdgpu.scaled_ext_packed"(%arg38, %arg39) <{index = 0 : i32}> : (vector<2xf8E5M2>, f32) -> vector<2xf16>
    "func.return"(%19) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf8E5M2>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_scalar_f8e5m2_bf16"}> ({
  ^bb0(%arg36: vector<2xf8E5M2>, %arg37: f32):
    %18 = "amdgpu.scaled_ext_packed"(%arg36, %arg37) <{index = 0 : i32}> : (vector<2xf8E5M2>, f32) -> vector<2xbf16>
    "func.return"(%18) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf4E2M1FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_full_f4e2m1_f32"}> ({
  ^bb0(%arg34: vector<8xf4E2M1FN>, %arg35: f32):
    %17 = "amdgpu.scaled_ext_packed"(%arg34, %arg35) <{index = 0 : i32}> : (vector<8xf4E2M1FN>, f32) -> vector<2xf32>
    "func.return"(%17) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf4E2M1FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_full_f4e2m1_f16"}> ({
  ^bb0(%arg32: vector<8xf4E2M1FN>, %arg33: f32):
    %16 = "amdgpu.scaled_ext_packed"(%arg32, %arg33) <{index = 0 : i32}> : (vector<8xf4E2M1FN>, f32) -> vector<2xf16>
    "func.return"(%16) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf4E2M1FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_full_f4e2m1_bf16"}> ({
  ^bb0(%arg30: vector<8xf4E2M1FN>, %arg31: f32):
    %15 = "amdgpu.scaled_ext_packed"(%arg30, %arg31) <{index = 0 : i32}> : (vector<8xf4E2M1FN>, f32) -> vector<2xbf16>
    "func.return"(%15) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf4E2M1FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_half_f4e2m1_f32"}> ({
  ^bb0(%arg28: vector<8xf4E2M1FN>, %arg29: f32):
    %14 = "amdgpu.scaled_ext_packed"(%arg28, %arg29) <{index = 0 : i32}> : (vector<8xf4E2M1FN>, f32) -> vector<2xf32>
    "func.return"(%14) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf4E2M1FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_half_f4e2m1_f16"}> ({
  ^bb0(%arg26: vector<4xf4E2M1FN>, %arg27: f32):
    %13 = "amdgpu.scaled_ext_packed"(%arg26, %arg27) <{index = 0 : i32}> : (vector<4xf4E2M1FN>, f32) -> vector<2xf16>
    "func.return"(%13) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf4E2M1FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_half_f4e2m1_bf16"}> ({
  ^bb0(%arg24: vector<4xf4E2M1FN>, %arg25: f32):
    %12 = "amdgpu.scaled_ext_packed"(%arg24, %arg25) <{index = 0 : i32}> : (vector<4xf4E2M1FN>, f32) -> vector<2xbf16>
    "func.return"(%12) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf4E2M1FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_scalar_f4e2m1_f32"}> ({
  ^bb0(%arg22: vector<2xf4E2M1FN>, %arg23: f32):
    %11 = "amdgpu.scaled_ext_packed"(%arg22, %arg23) <{index = 0 : i32}> : (vector<2xf4E2M1FN>, f32) -> vector<2xf32>
    "func.return"(%11) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf4E2M1FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_scalar_f4e2m1_f16"}> ({
  ^bb0(%arg20: vector<2xf4E2M1FN>, %arg21: f32):
    %10 = "amdgpu.scaled_ext_packed"(%arg20, %arg21) <{index = 0 : i32}> : (vector<2xf4E2M1FN>, f32) -> vector<2xf16>
    "func.return"(%10) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf4E2M1FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_scalar_f4e2m1_bf16"}> ({
  ^bb0(%arg18: vector<2xf4E2M1FN>, %arg19: f32):
    %9 = "amdgpu.scaled_ext_packed"(%arg18, %arg19) <{index = 0 : i32}> : (vector<2xf4E2M1FN>, f32) -> vector<2xbf16>
    "func.return"(%9) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf8E4M3FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_one_f8e4m3_f32"}> ({
  ^bb0(%arg16: vector<1xf8E4M3FN>, %arg17: f32):
    %8 = "amdgpu.scaled_ext_packed"(%arg16, %arg17) <{index = 0 : i32}> : (vector<1xf8E4M3FN>, f32) -> vector<2xf32>
    "func.return"(%8) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf8E4M3FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_one_f8e4m3_f16"}> ({
  ^bb0(%arg14: vector<1xf8E4M3FN>, %arg15: f32):
    %7 = "amdgpu.scaled_ext_packed"(%arg14, %arg15) <{index = 0 : i32}> : (vector<1xf8E4M3FN>, f32) -> vector<2xf16>
    "func.return"(%7) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf8E4M3FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_one_f8e4m3_bf16"}> ({
  ^bb0(%arg12: vector<1xf8E4M3FN>, %arg13: f32):
    %6 = "amdgpu.scaled_ext_packed"(%arg12, %arg13) <{index = 0 : i32}> : (vector<1xf8E4M3FN>, f32) -> vector<2xbf16>
    "func.return"(%6) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf8E5M2>, f32) -> vector<2xf32>, sym_name = "scaled_ext_one_f8e5m2_f32"}> ({
  ^bb0(%arg10: vector<1xf8E5M2>, %arg11: f32):
    %5 = "amdgpu.scaled_ext_packed"(%arg10, %arg11) <{index = 0 : i32}> : (vector<1xf8E5M2>, f32) -> vector<2xf32>
    "func.return"(%5) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf8E5M2>, f32) -> vector<2xf16>, sym_name = "scaled_ext_one_f8e5m2_f16"}> ({
  ^bb0(%arg8: vector<1xf8E5M2>, %arg9: f32):
    %4 = "amdgpu.scaled_ext_packed"(%arg8, %arg9) <{index = 0 : i32}> : (vector<1xf8E5M2>, f32) -> vector<2xf16>
    "func.return"(%4) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf8E5M2>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_one_f8e5m2_bf16"}> ({
  ^bb0(%arg6: vector<1xf8E5M2>, %arg7: f32):
    %3 = "amdgpu.scaled_ext_packed"(%arg6, %arg7) <{index = 0 : i32}> : (vector<1xf8E5M2>, f32) -> vector<2xbf16>
    "func.return"(%3) : (vector<2xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf4E2M1FN>, f32) -> vector<2xf32>, sym_name = "scaled_ext_one_f4e2m1_f32"}> ({
  ^bb0(%arg4: vector<1xf4E2M1FN>, %arg5: f32):
    %2 = "amdgpu.scaled_ext_packed"(%arg4, %arg5) <{index = 0 : i32}> : (vector<1xf4E2M1FN>, f32) -> vector<2xf32>
    "func.return"(%2) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf4E2M1FN>, f32) -> vector<2xf16>, sym_name = "scaled_ext_one_f4e2m1_f16"}> ({
  ^bb0(%arg2: vector<1xf4E2M1FN>, %arg3: f32):
    %1 = "amdgpu.scaled_ext_packed"(%arg2, %arg3) <{index = 0 : i32}> : (vector<1xf4E2M1FN>, f32) -> vector<2xf16>
    "func.return"(%1) : (vector<2xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf4E2M1FN>, f32) -> vector<2xbf16>, sym_name = "scaled_ext_one_f4e2m1_bf16"}> ({
  ^bb0(%arg0: vector<1xf4E2M1FN>, %arg1: f32):
    %0 = "amdgpu.scaled_ext_packed"(%arg0, %arg1) <{index = 0 : i32}> : (vector<1xf4E2M1FN>, f32) -> vector<2xbf16>
    "func.return"(%0) : (vector<2xbf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept amdgpu_dialect_cover_22 {
            input: r#"func.func @packed_scaled_trunc_f8e4m3_f32(%v: vector<2xf32>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xf32> to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_f8e4m3_f32_vec1(%v: vector<1xf32>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xf32> to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_into_f8e4m3_f32(%v: vector<2xf32>, %existing: vector<4xf8E4M3FN>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xf32> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_into_f8e4m3_f32_vec1(%v: vector<1xf32>, %existing: vector<4xf8E4M3FN>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xf32> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_f8e4m3_f16(%v: vector<2xf16>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xf16> to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_f8e4m3_f16_vec1(%v: vector<1xf16>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xf16> to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_into_f8e4m3_f16(%v: vector<2xf16>, %existing: vector<4xf8E4M3FN>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_into_f8e4m3_f16_vec1(%v: vector<1xf16>, %existing: vector<4xf8E4M3FN>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_f8e4m3_bf16(%v: vector<2xbf16>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xbf16> to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_f8e4m3_bf16_vec1(%v: vector<1xbf16>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xbf16> to vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_into_f8e4m3_bf16(%v: vector<2xbf16>, %existing: vector<4xf8E4M3FN>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xbf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_into_f8e4m3_bf16_vec1(%v: vector<1xbf16>, %existing: vector<4xf8E4M3FN>, %scale: f32) -> vector<4xf8E4M3FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xbf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
  func.return %ret : vector<4xf8E4M3FN>
}

func.func @packed_scaled_trunc_f8e5m2_f32(%v: vector<2xf32>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xf32> to vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_f8e5m2_f32_vec1(%v: vector<1xf32>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xf32> to vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_into_f8e5m2_f32(%v: vector<2xf32>, %existing: vector<4xf8E5M2>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xf32> to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_into_f8e5m2_f32_vec1(%v: vector<1xf32>, %existing: vector<4xf8E5M2>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xf32> to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_f8e5m2_f16(%v: vector<2xf16>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xf16> to vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_f8e5m2_f16_vec1(%v: vector<1xf16>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xf16> to vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_into_f8e5m2_f16(%v: vector<2xf16>, %existing: vector<4xf8E5M2>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_into_f8e5m2_f16_vec1(%v: vector<1xf16>, %existing: vector<4xf8E5M2>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_f8e5m2_bf16(%v: vector<2xbf16>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xbf16> to vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_f8e5m2_bf16_vec1(%v: vector<1xbf16>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xbf16> to vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_into_f8e5m2_bf16(%v: vector<2xbf16>, %existing: vector<4xf8E5M2>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xbf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_into_f8e5m2_bf16_vec1(%v: vector<1xbf16>, %existing: vector<4xf8E5M2>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xbf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}

func.func @packed_scaled_trunc_f4e2m1_f32(%v: vector<2xf32>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xf32> to vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_f4e2m1_f32_vec1(%v: vector<1xf32>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xf32> to vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_into_f4e2m1_f32(%v: vector<2xf32>, %existing: vector<8xf4E2M1FN>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xf32> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_into_f4e2m1_f32_vec1(%v: vector<1xf32>, %existing: vector<8xf4E2M1FN>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xf32> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_f4e2m1_f16(%v: vector<2xf16>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xf16> to vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_f4e2m1_f16_vec1(%v: vector<1xf16>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xf16> to vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_into_f4e2m1_f16(%v: vector<2xf16>, %existing: vector<8xf4E2M1FN>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_into_f4e2m1_f16_vec1(%v: vector<1xf16>, %existing: vector<8xf4E2M1FN>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_f4e2m1_bf16(%v: vector<2xbf16>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xbf16> to vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_f4e2m1_bf16_vec1(%v: vector<1xbf16>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<1xbf16> to vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_into_f4e2m1_bf16(%v: vector<2xbf16>, %existing: vector<8xf4E2M1FN>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xbf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}

func.func @packed_scaled_trunc_into_f4e2m1_bf16_vec1(%v: vector<1xbf16>, %existing: vector<8xf4E2M1FN>, %scale: f32) -> vector<8xf4E2M1FN> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<1xbf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
  func.return %ret : vector<8xf4E2M1FN>
}
"#,
            custom: r#"module {
  func.func @packed_scaled_trunc_f8e4m3_f32(%arg0: vector<2xf32>, %arg1: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xf32> to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_f8e4m3_f32_vec1(%arg0: vector<1xf32>, %arg1: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xf32> to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_into_f8e4m3_f32(%arg0: vector<2xf32>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xf32> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_into_f8e4m3_f32_vec1(%arg0: vector<1xf32>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xf32> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_f8e4m3_f16(%arg0: vector<2xf16>, %arg1: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xf16> to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_f8e4m3_f16_vec1(%arg0: vector<1xf16>, %arg1: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xf16> to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_into_f8e4m3_f16(%arg0: vector<2xf16>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_into_f8e4m3_f16_vec1(%arg0: vector<1xf16>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_f8e4m3_bf16(%arg0: vector<2xbf16>, %arg1: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xbf16> to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_f8e4m3_bf16_vec1(%arg0: vector<1xbf16>, %arg1: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xbf16> to vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_into_f8e4m3_bf16(%arg0: vector<2xbf16>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xbf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_into_f8e4m3_bf16_vec1(%arg0: vector<1xbf16>, %arg1: vector<4xf8E4M3FN>, %arg2: f32) -> vector<4xf8E4M3FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xbf16> to vector<4xf8E4M3FN> into vector<4xf8E4M3FN>
    return %0 : vector<4xf8E4M3FN>
  }
  func.func @packed_scaled_trunc_f8e5m2_f32(%arg0: vector<2xf32>, %arg1: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xf32> to vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_f8e5m2_f32_vec1(%arg0: vector<1xf32>, %arg1: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xf32> to vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_into_f8e5m2_f32(%arg0: vector<2xf32>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xf32> to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_into_f8e5m2_f32_vec1(%arg0: vector<1xf32>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xf32> to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_f8e5m2_f16(%arg0: vector<2xf16>, %arg1: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xf16> to vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_f8e5m2_f16_vec1(%arg0: vector<1xf16>, %arg1: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xf16> to vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_into_f8e5m2_f16(%arg0: vector<2xf16>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_into_f8e5m2_f16_vec1(%arg0: vector<1xf16>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_f8e5m2_bf16(%arg0: vector<2xbf16>, %arg1: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xbf16> to vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_f8e5m2_bf16_vec1(%arg0: vector<1xbf16>, %arg1: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xbf16> to vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_into_f8e5m2_bf16(%arg0: vector<2xbf16>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xbf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_into_f8e5m2_bf16_vec1(%arg0: vector<1xbf16>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xbf16> to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
  func.func @packed_scaled_trunc_f4e2m1_f32(%arg0: vector<2xf32>, %arg1: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xf32> to vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_f4e2m1_f32_vec1(%arg0: vector<1xf32>, %arg1: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xf32> to vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_into_f4e2m1_f32(%arg0: vector<2xf32>, %arg1: vector<8xf4E2M1FN>, %arg2: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xf32> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_into_f4e2m1_f32_vec1(%arg0: vector<1xf32>, %arg1: vector<8xf4E2M1FN>, %arg2: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xf32> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_f4e2m1_f16(%arg0: vector<2xf16>, %arg1: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xf16> to vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_f4e2m1_f16_vec1(%arg0: vector<1xf16>, %arg1: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xf16> to vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_into_f4e2m1_f16(%arg0: vector<2xf16>, %arg1: vector<8xf4E2M1FN>, %arg2: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_into_f4e2m1_f16_vec1(%arg0: vector<1xf16>, %arg1: vector<8xf4E2M1FN>, %arg2: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_f4e2m1_bf16(%arg0: vector<2xbf16>, %arg1: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xbf16> to vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_f4e2m1_bf16_vec1(%arg0: vector<1xbf16>, %arg1: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<1xbf16> to vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_into_f4e2m1_bf16(%arg0: vector<2xbf16>, %arg1: vector<8xf4E2M1FN>, %arg2: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xbf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
  func.func @packed_scaled_trunc_into_f4e2m1_bf16_vec1(%arg0: vector<1xbf16>, %arg1: vector<8xf4E2M1FN>, %arg2: f32) -> vector<8xf4E2M1FN> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<1xbf16> to vector<8xf4E2M1FN> into vector<8xf4E2M1FN>
    return %0 : vector<8xf4E2M1FN>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_f8e4m3_f32"}> ({
  ^bb0(%arg88: vector<2xf32>, %arg89: f32):
    %35 = "amdgpu.packed_scaled_trunc"(%arg88, %arg89) <{index = 0 : i32}> : (vector<2xf32>, f32) -> vector<4xf8E4M3FN>
    "func.return"(%35) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_f8e4m3_f32_vec1"}> ({
  ^bb0(%arg86: vector<1xf32>, %arg87: f32):
    %34 = "amdgpu.packed_scaled_trunc"(%arg86, %arg87) <{index = 0 : i32}> : (vector<1xf32>, f32) -> vector<4xf8E4M3FN>
    "func.return"(%34) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, vector<4xf8E4M3FN>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_into_f8e4m3_f32"}> ({
  ^bb0(%arg83: vector<2xf32>, %arg84: vector<4xf8E4M3FN>, %arg85: f32):
    %33 = "amdgpu.packed_scaled_trunc"(%arg83, %arg85, %arg84) <{index = 0 : i32}> : (vector<2xf32>, f32, vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "func.return"(%33) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>, vector<4xf8E4M3FN>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_into_f8e4m3_f32_vec1"}> ({
  ^bb0(%arg80: vector<1xf32>, %arg81: vector<4xf8E4M3FN>, %arg82: f32):
    %32 = "amdgpu.packed_scaled_trunc"(%arg80, %arg82, %arg81) <{index = 0 : i32}> : (vector<1xf32>, f32, vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "func.return"(%32) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_f8e4m3_f16"}> ({
  ^bb0(%arg78: vector<2xf16>, %arg79: f32):
    %31 = "amdgpu.packed_scaled_trunc"(%arg78, %arg79) <{index = 0 : i32}> : (vector<2xf16>, f32) -> vector<4xf8E4M3FN>
    "func.return"(%31) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf16>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_f8e4m3_f16_vec1"}> ({
  ^bb0(%arg76: vector<1xf16>, %arg77: f32):
    %30 = "amdgpu.packed_scaled_trunc"(%arg76, %arg77) <{index = 0 : i32}> : (vector<1xf16>, f32) -> vector<4xf8E4M3FN>
    "func.return"(%30) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<4xf8E4M3FN>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_into_f8e4m3_f16"}> ({
  ^bb0(%arg73: vector<2xf16>, %arg74: vector<4xf8E4M3FN>, %arg75: f32):
    %29 = "amdgpu.packed_scaled_trunc"(%arg73, %arg75, %arg74) <{index = 0 : i32}> : (vector<2xf16>, f32, vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "func.return"(%29) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf16>, vector<4xf8E4M3FN>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_into_f8e4m3_f16_vec1"}> ({
  ^bb0(%arg70: vector<1xf16>, %arg71: vector<4xf8E4M3FN>, %arg72: f32):
    %28 = "amdgpu.packed_scaled_trunc"(%arg70, %arg72, %arg71) <{index = 0 : i32}> : (vector<1xf16>, f32, vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "func.return"(%28) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_f8e4m3_bf16"}> ({
  ^bb0(%arg68: vector<2xbf16>, %arg69: f32):
    %27 = "amdgpu.packed_scaled_trunc"(%arg68, %arg69) <{index = 0 : i32}> : (vector<2xbf16>, f32) -> vector<4xf8E4M3FN>
    "func.return"(%27) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xbf16>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_f8e4m3_bf16_vec1"}> ({
  ^bb0(%arg66: vector<1xbf16>, %arg67: f32):
    %26 = "amdgpu.packed_scaled_trunc"(%arg66, %arg67) <{index = 0 : i32}> : (vector<1xbf16>, f32) -> vector<4xf8E4M3FN>
    "func.return"(%26) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, vector<4xf8E4M3FN>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_into_f8e4m3_bf16"}> ({
  ^bb0(%arg63: vector<2xbf16>, %arg64: vector<4xf8E4M3FN>, %arg65: f32):
    %25 = "amdgpu.packed_scaled_trunc"(%arg63, %arg65, %arg64) <{index = 0 : i32}> : (vector<2xbf16>, f32, vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "func.return"(%25) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xbf16>, vector<4xf8E4M3FN>, f32) -> vector<4xf8E4M3FN>, sym_name = "packed_scaled_trunc_into_f8e4m3_bf16_vec1"}> ({
  ^bb0(%arg60: vector<1xbf16>, %arg61: vector<4xf8E4M3FN>, %arg62: f32):
    %24 = "amdgpu.packed_scaled_trunc"(%arg60, %arg62, %arg61) <{index = 0 : i32}> : (vector<1xbf16>, f32, vector<4xf8E4M3FN>) -> vector<4xf8E4M3FN>
    "func.return"(%24) : (vector<4xf8E4M3FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_f8e5m2_f32"}> ({
  ^bb0(%arg58: vector<2xf32>, %arg59: f32):
    %23 = "amdgpu.packed_scaled_trunc"(%arg58, %arg59) <{index = 0 : i32}> : (vector<2xf32>, f32) -> vector<4xf8E5M2>
    "func.return"(%23) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_f8e5m2_f32_vec1"}> ({
  ^bb0(%arg56: vector<1xf32>, %arg57: f32):
    %22 = "amdgpu.packed_scaled_trunc"(%arg56, %arg57) <{index = 0 : i32}> : (vector<1xf32>, f32) -> vector<4xf8E5M2>
    "func.return"(%22) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, vector<4xf8E5M2>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_into_f8e5m2_f32"}> ({
  ^bb0(%arg53: vector<2xf32>, %arg54: vector<4xf8E5M2>, %arg55: f32):
    %21 = "amdgpu.packed_scaled_trunc"(%arg53, %arg55, %arg54) <{index = 0 : i32}> : (vector<2xf32>, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%21) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>, vector<4xf8E5M2>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_into_f8e5m2_f32_vec1"}> ({
  ^bb0(%arg50: vector<1xf32>, %arg51: vector<4xf8E5M2>, %arg52: f32):
    %20 = "amdgpu.packed_scaled_trunc"(%arg50, %arg52, %arg51) <{index = 0 : i32}> : (vector<1xf32>, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%20) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_f8e5m2_f16"}> ({
  ^bb0(%arg48: vector<2xf16>, %arg49: f32):
    %19 = "amdgpu.packed_scaled_trunc"(%arg48, %arg49) <{index = 0 : i32}> : (vector<2xf16>, f32) -> vector<4xf8E5M2>
    "func.return"(%19) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf16>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_f8e5m2_f16_vec1"}> ({
  ^bb0(%arg46: vector<1xf16>, %arg47: f32):
    %18 = "amdgpu.packed_scaled_trunc"(%arg46, %arg47) <{index = 0 : i32}> : (vector<1xf16>, f32) -> vector<4xf8E5M2>
    "func.return"(%18) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<4xf8E5M2>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_into_f8e5m2_f16"}> ({
  ^bb0(%arg43: vector<2xf16>, %arg44: vector<4xf8E5M2>, %arg45: f32):
    %17 = "amdgpu.packed_scaled_trunc"(%arg43, %arg45, %arg44) <{index = 0 : i32}> : (vector<2xf16>, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%17) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf16>, vector<4xf8E5M2>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_into_f8e5m2_f16_vec1"}> ({
  ^bb0(%arg40: vector<1xf16>, %arg41: vector<4xf8E5M2>, %arg42: f32):
    %16 = "amdgpu.packed_scaled_trunc"(%arg40, %arg42, %arg41) <{index = 0 : i32}> : (vector<1xf16>, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%16) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_f8e5m2_bf16"}> ({
  ^bb0(%arg38: vector<2xbf16>, %arg39: f32):
    %15 = "amdgpu.packed_scaled_trunc"(%arg38, %arg39) <{index = 0 : i32}> : (vector<2xbf16>, f32) -> vector<4xf8E5M2>
    "func.return"(%15) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xbf16>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_f8e5m2_bf16_vec1"}> ({
  ^bb0(%arg36: vector<1xbf16>, %arg37: f32):
    %14 = "amdgpu.packed_scaled_trunc"(%arg36, %arg37) <{index = 0 : i32}> : (vector<1xbf16>, f32) -> vector<4xf8E5M2>
    "func.return"(%14) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, vector<4xf8E5M2>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_into_f8e5m2_bf16"}> ({
  ^bb0(%arg33: vector<2xbf16>, %arg34: vector<4xf8E5M2>, %arg35: f32):
    %13 = "amdgpu.packed_scaled_trunc"(%arg33, %arg35, %arg34) <{index = 0 : i32}> : (vector<2xbf16>, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%13) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xbf16>, vector<4xf8E5M2>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_into_f8e5m2_bf16_vec1"}> ({
  ^bb0(%arg30: vector<1xbf16>, %arg31: vector<4xf8E5M2>, %arg32: f32):
    %12 = "amdgpu.packed_scaled_trunc"(%arg30, %arg32, %arg31) <{index = 0 : i32}> : (vector<1xbf16>, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%12) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_f4e2m1_f32"}> ({
  ^bb0(%arg28: vector<2xf32>, %arg29: f32):
    %11 = "amdgpu.packed_scaled_trunc"(%arg28, %arg29) <{index = 0 : i32}> : (vector<2xf32>, f32) -> vector<8xf4E2M1FN>
    "func.return"(%11) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_f4e2m1_f32_vec1"}> ({
  ^bb0(%arg26: vector<1xf32>, %arg27: f32):
    %10 = "amdgpu.packed_scaled_trunc"(%arg26, %arg27) <{index = 0 : i32}> : (vector<1xf32>, f32) -> vector<8xf4E2M1FN>
    "func.return"(%10) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, vector<8xf4E2M1FN>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_into_f4e2m1_f32"}> ({
  ^bb0(%arg23: vector<2xf32>, %arg24: vector<8xf4E2M1FN>, %arg25: f32):
    %9 = "amdgpu.packed_scaled_trunc"(%arg23, %arg25, %arg24) <{index = 0 : i32}> : (vector<2xf32>, f32, vector<8xf4E2M1FN>) -> vector<8xf4E2M1FN>
    "func.return"(%9) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf32>, vector<8xf4E2M1FN>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_into_f4e2m1_f32_vec1"}> ({
  ^bb0(%arg20: vector<1xf32>, %arg21: vector<8xf4E2M1FN>, %arg22: f32):
    %8 = "amdgpu.packed_scaled_trunc"(%arg20, %arg22, %arg21) <{index = 0 : i32}> : (vector<1xf32>, f32, vector<8xf4E2M1FN>) -> vector<8xf4E2M1FN>
    "func.return"(%8) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_f4e2m1_f16"}> ({
  ^bb0(%arg18: vector<2xf16>, %arg19: f32):
    %7 = "amdgpu.packed_scaled_trunc"(%arg18, %arg19) <{index = 0 : i32}> : (vector<2xf16>, f32) -> vector<8xf4E2M1FN>
    "func.return"(%7) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf16>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_f4e2m1_f16_vec1"}> ({
  ^bb0(%arg16: vector<1xf16>, %arg17: f32):
    %6 = "amdgpu.packed_scaled_trunc"(%arg16, %arg17) <{index = 0 : i32}> : (vector<1xf16>, f32) -> vector<8xf4E2M1FN>
    "func.return"(%6) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<8xf4E2M1FN>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_into_f4e2m1_f16"}> ({
  ^bb0(%arg13: vector<2xf16>, %arg14: vector<8xf4E2M1FN>, %arg15: f32):
    %5 = "amdgpu.packed_scaled_trunc"(%arg13, %arg15, %arg14) <{index = 0 : i32}> : (vector<2xf16>, f32, vector<8xf4E2M1FN>) -> vector<8xf4E2M1FN>
    "func.return"(%5) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xf16>, vector<8xf4E2M1FN>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_into_f4e2m1_f16_vec1"}> ({
  ^bb0(%arg10: vector<1xf16>, %arg11: vector<8xf4E2M1FN>, %arg12: f32):
    %4 = "amdgpu.packed_scaled_trunc"(%arg10, %arg12, %arg11) <{index = 0 : i32}> : (vector<1xf16>, f32, vector<8xf4E2M1FN>) -> vector<8xf4E2M1FN>
    "func.return"(%4) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_f4e2m1_bf16"}> ({
  ^bb0(%arg8: vector<2xbf16>, %arg9: f32):
    %3 = "amdgpu.packed_scaled_trunc"(%arg8, %arg9) <{index = 0 : i32}> : (vector<2xbf16>, f32) -> vector<8xf4E2M1FN>
    "func.return"(%3) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xbf16>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_f4e2m1_bf16_vec1"}> ({
  ^bb0(%arg6: vector<1xbf16>, %arg7: f32):
    %2 = "amdgpu.packed_scaled_trunc"(%arg6, %arg7) <{index = 0 : i32}> : (vector<1xbf16>, f32) -> vector<8xf4E2M1FN>
    "func.return"(%2) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xbf16>, vector<8xf4E2M1FN>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_into_f4e2m1_bf16"}> ({
  ^bb0(%arg3: vector<2xbf16>, %arg4: vector<8xf4E2M1FN>, %arg5: f32):
    %1 = "amdgpu.packed_scaled_trunc"(%arg3, %arg5, %arg4) <{index = 0 : i32}> : (vector<2xbf16>, f32, vector<8xf4E2M1FN>) -> vector<8xf4E2M1FN>
    "func.return"(%1) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xbf16>, vector<8xf4E2M1FN>, f32) -> vector<8xf4E2M1FN>, sym_name = "packed_scaled_trunc_into_f4e2m1_bf16_vec1"}> ({
  ^bb0(%arg0: vector<1xbf16>, %arg1: vector<8xf4E2M1FN>, %arg2: f32):
    %0 = "amdgpu.packed_scaled_trunc"(%arg0, %arg2, %arg1) <{index = 0 : i32}> : (vector<1xbf16>, f32, vector<8xf4E2M1FN>) -> vector<8xf4E2M1FN>
    "func.return"(%0) : (vector<8xf4E2M1FN>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
