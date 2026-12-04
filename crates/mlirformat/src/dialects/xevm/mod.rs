//! The `xevm` dialect, as upstream's `XeVMOps.td`, `LLVMTypes.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod blockload;
pub use blockload::*;
mod blockload2d;
pub use blockload2d::*;
mod blockprefetch2d;
pub use blockprefetch2d::*;
mod blockstore;
pub use blockstore::*;
mod blockstore2d;
pub use blockstore2d::*;
mod extf;
pub use extf::*;
mod group_count_x;
pub use group_count_x::*;
mod group_count_y;
pub use group_count_y::*;
mod group_count_z;
pub use group_count_z::*;
mod group_id_x;
pub use group_id_x::*;
mod group_id_y;
pub use group_id_y::*;
mod group_id_z;
pub use group_id_z::*;
mod lane_id;
pub use lane_id::*;
mod local_id_x;
pub use local_id_x::*;
mod local_id_y;
pub use local_id_y::*;
mod local_id_z;
pub use local_id_z::*;
mod local_size_x;
pub use local_size_x::*;
mod local_size_y;
pub use local_size_y::*;
mod local_size_z;
pub use local_size_z::*;
mod memfence;
pub use memfence::*;
mod mma;
pub use mma::*;
mod mma_mx;
pub use mma_mx::*;
mod prefetch;
pub use prefetch::*;
mod subgroup_id;
pub use subgroup_id::*;
mod subgroup_size;
pub use subgroup_size::*;
mod truncf;
pub use truncf::*;

/// The `xevm` dialect.
#[mlircontext::dialect(
    "xevm",
    ops = [
        BlockLoad2dOp<'a>,
        BlockLoadOp<'a>,
        BlockPrefetch2dOp<'a>,
        BlockStore2dOp<'a>,
        BlockStoreOp<'a>,
        ExtfOp<'a>,
        GridDimXOp<'a>,
        GridDimYOp<'a>,
        GridDimZOp<'a>,
        LaneIdOp<'a>,
        MMAMxOp<'a>,
        MMAOp<'a>,
        MemfenceOp<'a>,
        PrefetchOp<'a>,
        SubgroupIdOp<'a>,
        SubgroupSizeOp<'a>,
        TruncfOp<'a>,
        WorkgroupDimXOp<'a>,
        WorkgroupDimYOp<'a>,
        WorkgroupDimZOp<'a>,
        WorkgroupIdXOp<'a>,
        WorkgroupIdYOp<'a>,
        WorkgroupIdZOp<'a>,
        WorkitemIdXOp<'a>,
        WorkitemIdYOp<'a>,
        WorkitemIdZOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum XevmDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept xevm_combined_0 {
            input: r#"llvm.func @xevm_special_ids() -> i32 {
  %1 = xevm.local_id.x : i32
  %2 = xevm.local_id.y : i32
  %3 = xevm.local_id.z : i32
  %4 = xevm.local_size.x : i32
  %5 = xevm.local_size.y : i32
  %6 = xevm.local_size.z : i32
  %7 = xevm.group_id.x : i32
  %8 = xevm.group_id.y : i32
  %9 = xevm.group_id.z : i32
  %10 = xevm.group_count.x : i32
  %11 = xevm.group_count.y : i32
  %12 = xevm.group_count.z : i32
  %14 = xevm.lane_id : i32
  %39 = xevm.subgroup_size : i32
  %40 = xevm.subgroup_id : i32
  llvm.return %1 : i32
}
"#,
            custom: r#"module {
  llvm.func @xevm_special_ids() -> i32 {
    %0 = xevm.local_id.x : i32
    %1 = xevm.local_id.y : i32
    %2 = xevm.local_id.z : i32
    %3 = xevm.local_size.x : i32
    %4 = xevm.local_size.y : i32
    %5 = xevm.local_size.z : i32
    %6 = xevm.group_id.x : i32
    %7 = xevm.group_id.y : i32
    %8 = xevm.group_id.z : i32
    %9 = xevm.group_count.x : i32
    %10 = xevm.group_count.y : i32
    %11 = xevm.group_count.z : i32
    %12 = xevm.lane_id : i32
    %13 = xevm.subgroup_size : i32
    %14 = xevm.subgroup_id : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "xevm_special_ids", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "xevm.local_id.x"() : () -> i32
    %1 = "xevm.local_id.y"() : () -> i32
    %2 = "xevm.local_id.z"() : () -> i32
    %3 = "xevm.local_size.x"() : () -> i32
    %4 = "xevm.local_size.y"() : () -> i32
    %5 = "xevm.local_size.z"() : () -> i32
    %6 = "xevm.group_id.x"() : () -> i32
    %7 = "xevm.group_id.y"() : () -> i32
    %8 = "xevm.group_id.z"() : () -> i32
    %9 = "xevm.group_count.x"() : () -> i32
    %10 = "xevm.group_count.y"() : () -> i32
    %11 = "xevm.group_count.z"() : () -> i32
    %12 = "xevm.lane_id"() : () -> i32
    %13 = "xevm.subgroup_size"() : () -> i32
    %14 = "xevm.subgroup_id"() : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xevm_dialect_cover_0 {
            input: r#"module @gemm attributes {gpu.container_module} {
  gpu.module @kernel {
    gpu.func @block_scaled_dpas_e2m1(%a: !llvm.ptr<1>, %b: !llvm.ptr<1>, %c: !llvm.ptr<1>) kernel {
      // TODO: some values are related can be derived from others like the following.
      // %M = arith.constant 8 : i32
      // %N = arith.constant 16 : i32
      // %K = arith.constant 8 : i32
      // %load_a_elem_bitwidth = arith.constant 32 : i32
      // %a_elem_bitwidth = arith.constant 16 : i32
      // %mx_elem_bitwidth = arith.constant 8 : i32
      // %load_a_pack_ratio = arith.divsi %load_a_elem_bitwidth, %a_elem_bitwidth : i32
      // %mx_pack_ratio = arith.divsi %load_a_elem_bitwidth, %mx_elem_bitwidth : i32
      // %load_a_K = arith.muli %K, %load_a_pack_ratio : i32
      // %load_b_K = arith.muli %K, %mx_pack_ratio : i32

      %x = arith.constant 0 : i32
      %y = arith.constant 0 : i32
      // Use constant A for simplifying the example. In real case, A will be loaded from memory.
      %loaded_a_casted = arith.constant dense<1.0> : vector<16xf16>
      %a_trunc_partial = xevm.truncf %loaded_a_casted { src_etype = f16, dst_etype = e2m1 } : (vector<16xf16>) -> vector<8xi8>
      %a_trunc = vector.shuffle %a_trunc_partial, %a_trunc_partial [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] : vector<8xi8>, vector<8xi8>
      // %a_trunc = arith.constant dense<0x22> : vector<16xi8>

      %a_trunc_casted = vector.bitcast %a_trunc : vector<16xi8> to vector<8xi16>

      %base_width_b = arith.constant 16 : i32
      %base_height_b = arith.constant 32 : i32
      %base_pitch_b = arith.constant 16 : i32
      // B is already in e2m1, and it will be used as is for MMA.
      // So the blockload2d op is configured to load normally with 8bit element bitwidth
      // with pack_register request.
      %loaded_b = xevm.blockload2d %b, %base_width_b, %base_height_b, %base_pitch_b, %x, %y
          <{elem_size_in_bits=8 : i32, tile_width=16 : i32, tile_height=32 : i32, v_blocks=1 : i32,
            transpose=false, pack_register=true}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>

      // Note: scale is not computed. Constant values are used for simplifying the example
      %scale_a = arith.constant dense<1.0> : vector<2xf8E8M0FNU>
      %scale_b = arith.constant dense<1.0> : vector<2xf8E8M0FNU>
      %scale_a_casted = vector.bitcast %scale_a : vector<2xf8E8M0FNU> to vector<2xi8>
      %scale_b_casted = vector.bitcast %scale_b : vector<2xf8E8M0FNU> to vector<2xi8>
      // Note: c is not loaded. constant vector is used for simplifying the example
      %loaded_c_casted = arith.constant dense<0.0> : vector<8xf32>

      %c_result = xevm.mma_mx %a_trunc_casted, %loaded_b, %scale_a_casted, %scale_b_casted, %loaded_c_casted
          {shape=<m=8, n=16, k=64>, types=<d=f32, a=e2m1, b=e2m1, c=f32>}
          : (vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>, vector<8xf32>) -> vector<8xf32>
      %c_result_casted = vector.bitcast %c_result : vector<8xf32> to vector<8xi32>

      %base_width_c = arith.constant 64 : i32
      %base_height_c = arith.constant 8 : i32
      %base_pitch_c = arith.constant 64 : i32
      xevm.blockstore2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %c_result_casted
          <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32}>
          : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
      gpu.return
    }
  }

  func.func @test(%a : memref<8x64xf16>, %b : memref<32x16xi8>, %c : memref<8x16xf32>) -> memref<8x16xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index

    %memref_a = gpu.alloc() : memref<8x64xf16>
    gpu.memcpy %memref_a, %a : memref<8x64xf16>, memref<8x64xf16>
    %a_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_a : memref<8x64xf16> -> index
    %a_ptr_as_i64 = arith.index_cast %a_ptr_as_idx : index to i64
    %a_ptr = llvm.inttoptr %a_ptr_as_i64 : i64 to !llvm.ptr
    %a_ptr_casted = llvm.addrspacecast %a_ptr : !llvm.ptr to !llvm.ptr<1>

    %memref_b = gpu.alloc() : memref<32x16xi8>
    gpu.memcpy %memref_b, %b : memref<32x16xi8>, memref<32x16xi8>
    %b_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_b : memref<32x16xi8> -> index
    %b_ptr_as_i64 = arith.index_cast %b_ptr_as_idx : index to i64
    %b_ptr = llvm.inttoptr %b_ptr_as_i64 : i64 to !llvm.ptr
    %b_ptr_casted = llvm.addrspacecast %b_ptr : !llvm.ptr to !llvm.ptr<1>

    %memref_c = gpu.alloc() : memref<8x16xf32>
    gpu.memcpy %memref_c, %c : memref<8x16xf32>, memref<8x16xf32>
    %c_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_c : memref<8x16xf32> -> index
    %c_ptr_as_i64 = arith.index_cast %c_ptr_as_idx : index to i64
    %c_ptr = llvm.inttoptr %c_ptr_as_i64 : i64 to !llvm.ptr
    %c_ptr_casted = llvm.addrspacecast %c_ptr : !llvm.ptr to !llvm.ptr<1>

    gpu.launch_func @kernel::@block_scaled_dpas_e2m1 blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)
        args(%a_ptr_casted : !llvm.ptr<1>, %b_ptr_casted : !llvm.ptr<1>, %c_ptr_casted : !llvm.ptr<1>)
    gpu.dealloc %memref_a : memref<8x64xf16>
    gpu.dealloc %memref_b : memref<32x16xi8>
    %res = memref.alloc() : memref<8x16xf32>
    gpu.memcpy %res, %memref_c : memref<8x16xf32>, memref<8x16xf32>
    gpu.dealloc %memref_c : memref<8x16xf32>
    return %res : memref<8x16xf32>
  }

  func.func @main() attributes {llvm.emit_c_interface} {

    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c32 = arith.constant 32 : index
    %c64 = arith.constant 64 : index
    %c1f16 = arith.constant 1.0 : f16
    %c1e2m1packed = arith.constant 0x22 : i8
    %c0f32 = arith.constant 0.0 : f32

    %A = memref.alloc() : memref<8x64xf16>
    scf.for %i = %c0 to %c8 step %c1 {
      scf.for %j = %c0 to %c64 step %c1 {
        memref.store %c1f16, %A[%i, %j] : memref<8x64xf16>
      }
    }

    %B = memref.alloc() : memref<32x16xi8>
    scf.for %i = %c0 to %c32 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        memref.store %c1e2m1packed, %B[%i, %j] : memref<32x16xi8>
      }
    }

    %C = memref.alloc() : memref<8x16xf32>
    scf.for %i = %c0 to %c8 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        memref.store %c0f32, %C[%i, %j] : memref<8x16xf32>
      }
    }

    %C_res = call @test(%A, %B, %C) : (memref<8x64xf16>, memref<32x16xi8>, memref<8x16xf32>) -> memref<8x16xf32>
    %C_cast = memref.cast %C_res : memref<8x16xf32> to memref<*xf32>
    call @printMemrefF32(%C_cast) : (memref<*xf32>) -> ()

    memref.dealloc %A : memref<8x64xf16>
    memref.dealloc %B : memref<32x16xi8>
    memref.dealloc %C : memref<8x16xf32>
    memref.dealloc %C_res : memref<8x16xf32>
    return
  }
  func.func private @printMemrefF32(%ptr : memref<*xf32>) attributes { llvm.emit_c_interface }

}
"#,
            custom: r#"module @gemm attributes {gpu.container_module} {
  gpu.module @kernel {
    gpu.func @block_scaled_dpas_e2m1(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<1>, %arg2: !llvm.ptr<1>) kernel {
      %c0_i32 = arith.constant 0 : i32
      %c0_i32_0 = arith.constant 0 : i32
      %cst = arith.constant dense<1.000000e+00> : vector<16xf16>
      %0 = xevm.truncf %cst {src_etype = f16, dst_etype = e2m1} : (vector<16xf16>) -> vector<8xi8>
      %1 = vector.shuffle %0, %0 [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] : vector<8xi8>, vector<8xi8>
      %2 = vector.bitcast %1 : vector<16xi8> to vector<8xi16>
      %c16_i32 = arith.constant 16 : i32
      %c32_i32 = arith.constant 32 : i32
      %c16_i32_1 = arith.constant 16 : i32
      %3 = xevm.blockload2d %arg1, %c16_i32, %c32_i32, %c16_i32_1, %c0_i32, %c0_i32_0 <{elem_size_in_bits = 8 : i32, pack_register = true, tile_height = 32 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
      %cst_2 = arith.constant dense<1.000000e+00> : vector<2xf8E8M0FNU>
      %cst_3 = arith.constant dense<1.000000e+00> : vector<2xf8E8M0FNU>
      %4 = vector.bitcast %cst_2 : vector<2xf8E8M0FNU> to vector<2xi8>
      %5 = vector.bitcast %cst_3 : vector<2xf8E8M0FNU> to vector<2xi8>
      %cst_4 = arith.constant dense<0.000000e+00> : vector<8xf32>
      %6 = xevm.mma_mx %2, %3, %4, %5, %cst_4 {shape = <m = 8, n = 16, k = 64>, types = <d = f32, a = e2m1, b = e2m1, c = f32>} : (vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>, vector<8xf32>) -> vector<8xf32>
      %7 = vector.bitcast %6 : vector<8xf32> to vector<8xi32>
      %c64_i32 = arith.constant 64 : i32
      %c8_i32 = arith.constant 8 : i32
      %c64_i32_5 = arith.constant 64 : i32
      xevm.blockstore2d %arg2, %c64_i32, %c8_i32, %c64_i32_5, %c0_i32, %c0_i32_0, %7 <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
      gpu.return
    }
  }
  func.func @test(%arg0: memref<8x64xf16>, %arg1: memref<32x16xi8>, %arg2: memref<8x16xf32>) -> memref<8x16xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %memref = gpu.alloc  () : memref<8x64xf16>
    gpu.memcpy  %memref, %arg0 : memref<8x64xf16>, memref<8x64xf16>
    %intptr = memref.extract_aligned_pointer_as_index %memref : memref<8x64xf16> -> index
    %0 = arith.index_cast %intptr : index to i64
    %1 = llvm.inttoptr %0 : i64 to !llvm.ptr
    %2 = llvm.addrspacecast %1 : !llvm.ptr to !llvm.ptr<1>
    %memref_0 = gpu.alloc  () : memref<32x16xi8>
    gpu.memcpy  %memref_0, %arg1 : memref<32x16xi8>, memref<32x16xi8>
    %intptr_1 = memref.extract_aligned_pointer_as_index %memref_0 : memref<32x16xi8> -> index
    %3 = arith.index_cast %intptr_1 : index to i64
    %4 = llvm.inttoptr %3 : i64 to !llvm.ptr
    %5 = llvm.addrspacecast %4 : !llvm.ptr to !llvm.ptr<1>
    %memref_2 = gpu.alloc  () : memref<8x16xf32>
    gpu.memcpy  %memref_2, %arg2 : memref<8x16xf32>, memref<8x16xf32>
    %intptr_3 = memref.extract_aligned_pointer_as_index %memref_2 : memref<8x16xf32> -> index
    %6 = arith.index_cast %intptr_3 : index to i64
    %7 = llvm.inttoptr %6 : i64 to !llvm.ptr
    %8 = llvm.addrspacecast %7 : !llvm.ptr to !llvm.ptr<1>
    gpu.launch_func  @kernel::@block_scaled_dpas_e2m1 blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)  args(%2 : !llvm.ptr<1>, %5 : !llvm.ptr<1>, %8 : !llvm.ptr<1>)
    gpu.dealloc  %memref : memref<8x64xf16>
    gpu.dealloc  %memref_0 : memref<32x16xi8>
    %alloc = memref.alloc() : memref<8x16xf32>
    gpu.memcpy  %alloc, %memref_2 : memref<8x16xf32>, memref<8x16xf32>
    gpu.dealloc  %memref_2 : memref<8x16xf32>
    return %alloc : memref<8x16xf32>
  }
  func.func @main() attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c32 = arith.constant 32 : index
    %c64 = arith.constant 64 : index
    %cst = arith.constant 1.000000e+00 : f16
    %c34_i8 = arith.constant 34 : i8
    %cst_0 = arith.constant 0.000000e+00 : f32
    %alloc = memref.alloc() : memref<8x64xf16>
    scf.for %arg0 = %c0 to %c8 step %c1 {
      scf.for %arg1 = %c0 to %c64 step %c1 {
        memref.store %cst, %alloc[%arg0, %arg1] : memref<8x64xf16>
      }
    }
    %alloc_1 = memref.alloc() : memref<32x16xi8>
    scf.for %arg0 = %c0 to %c32 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %c34_i8, %alloc_1[%arg0, %arg1] : memref<32x16xi8>
      }
    }
    %alloc_2 = memref.alloc() : memref<8x16xf32>
    scf.for %arg0 = %c0 to %c8 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %cst_0, %alloc_2[%arg0, %arg1] : memref<8x16xf32>
      }
    }
    %0 = call @test(%alloc, %alloc_1, %alloc_2) : (memref<8x64xf16>, memref<32x16xi8>, memref<8x16xf32>) -> memref<8x16xf32>
    %cast = memref.cast %0 : memref<8x16xf32> to memref<*xf32>
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %alloc : memref<8x64xf16>
    memref.dealloc %alloc_1 : memref<32x16xi8>
    memref.dealloc %alloc_2 : memref<8x16xf32>
    memref.dealloc %0 : memref<8x16xf32>
    return
  }
  func.func private @printMemrefF32(memref<*xf32>) attributes {llvm.emit_c_interface}
}

"#,
            generic: r#""builtin.module"() <{sym_name = "gemm"}> ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<1>, !llvm.ptr<1>) -> (), kernel}> ({
    ^bb0(%arg9: !llvm.ptr<1>, %arg10: !llvm.ptr<1>, %arg11: !llvm.ptr<1>):
      %32 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %33 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %34 = "arith.constant"() <{value = dense<1.000000e+00> : vector<16xf16>}> : () -> vector<16xf16>
      %35 = "xevm.truncf"(%34) <{dst_etype = #xevm<dst_etype dst_etype = e2m1>, src_etype = #xevm<src_etype src_etype = f16>}> : (vector<16xf16>) -> vector<8xi8>
      %36 = "vector.shuffle"(%35, %35) <{mask = array<i64: 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15>}> : (vector<8xi8>, vector<8xi8>) -> vector<16xi8>
      %37 = "vector.bitcast"(%36) : (vector<16xi8>) -> vector<8xi16>
      %38 = "arith.constant"() <{value = 16 : i32}> : () -> i32
      %39 = "arith.constant"() <{value = 32 : i32}> : () -> i32
      %40 = "arith.constant"() <{value = 16 : i32}> : () -> i32
      %41 = "xevm.blockload2d"(%arg10, %38, %39, %40, %32, %33) <{elem_size_in_bits = 8 : i32, pack_register = true, tile_height = 32 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
      %42 = "arith.constant"() <{value = dense<1.000000e+00> : vector<2xf8E8M0FNU>}> : () -> vector<2xf8E8M0FNU>
      %43 = "arith.constant"() <{value = dense<1.000000e+00> : vector<2xf8E8M0FNU>}> : () -> vector<2xf8E8M0FNU>
      %44 = "vector.bitcast"(%42) : (vector<2xf8E8M0FNU>) -> vector<2xi8>
      %45 = "vector.bitcast"(%43) : (vector<2xf8E8M0FNU>) -> vector<2xi8>
      %46 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8xf32>}> : () -> vector<8xf32>
      %47 = "xevm.mma_mx"(%37, %41, %44, %45, %46) <{shape = #xevm.mma_shape<m = 8, n = 16, k = 64>, types = #xevm.mma_types<d = f32, a = e2m1, b = e2m1, c = f32>}> : (vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>, vector<8xf32>) -> vector<8xf32>
      %48 = "vector.bitcast"(%47) : (vector<8xf32>) -> vector<8xi32>
      %49 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      %50 = "arith.constant"() <{value = 8 : i32}> : () -> i32
      %51 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      "xevm.blockstore2d"(%arg11, %49, %50, %51, %32, %33, %48) <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "block_scaled_dpas_e2m1"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8x64xf16>, memref<32x16xi8>, memref<8x16xf32>) -> memref<8x16xf32>, sym_name = "test"}> ({
  ^bb0(%arg6: memref<8x64xf16>, %arg7: memref<32x16xi8>, %arg8: memref<8x16xf32>):
    %14 = "arith.constant"() <{value = 1 : index}> : () -> index
    %15 = "arith.constant"() <{value = 16 : index}> : () -> index
    %16 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<8x64xf16>
    "gpu.memcpy"(%16, %arg6) : (memref<8x64xf16>, memref<8x64xf16>) -> ()
    %17 = "memref.extract_aligned_pointer_as_index"(%16) : (memref<8x64xf16>) -> index
    %18 = "arith.index_cast"(%17) : (index) -> i64
    %19 = "llvm.inttoptr"(%18) : (i64) -> !llvm.ptr
    %20 = "llvm.addrspacecast"(%19) : (!llvm.ptr) -> !llvm.ptr<1>
    %21 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<32x16xi8>
    "gpu.memcpy"(%21, %arg7) : (memref<32x16xi8>, memref<32x16xi8>) -> ()
    %22 = "memref.extract_aligned_pointer_as_index"(%21) : (memref<32x16xi8>) -> index
    %23 = "arith.index_cast"(%22) : (index) -> i64
    %24 = "llvm.inttoptr"(%23) : (i64) -> !llvm.ptr
    %25 = "llvm.addrspacecast"(%24) : (!llvm.ptr) -> !llvm.ptr<1>
    %26 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<8x16xf32>
    "gpu.memcpy"(%26, %arg8) : (memref<8x16xf32>, memref<8x16xf32>) -> ()
    %27 = "memref.extract_aligned_pointer_as_index"(%26) : (memref<8x16xf32>) -> index
    %28 = "arith.index_cast"(%27) : (index) -> i64
    %29 = "llvm.inttoptr"(%28) : (i64) -> !llvm.ptr
    %30 = "llvm.addrspacecast"(%29) : (!llvm.ptr) -> !llvm.ptr<1>
    "gpu.launch_func"(%14, %14, %14, %15, %14, %14, %20, %25, %30) <{kernel = @kernel::@block_scaled_dpas_e2m1, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 3, 0>}> : (index, index, index, index, index, index, !llvm.ptr<1>, !llvm.ptr<1>, !llvm.ptr<1>) -> ()
    "gpu.dealloc"(%16) : (memref<8x64xf16>) -> ()
    "gpu.dealloc"(%21) : (memref<32x16xi8>) -> ()
    %31 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x16xf32>
    "gpu.memcpy"(%31, %26) : (memref<8x16xf32>, memref<8x16xf32>) -> ()
    "gpu.dealloc"(%26) : (memref<8x16xf32>) -> ()
    "func.return"(%31) : (memref<8x16xf32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 8 : index}> : () -> index
    %3 = "arith.constant"() <{value = 16 : index}> : () -> index
    %4 = "arith.constant"() <{value = 32 : index}> : () -> index
    %5 = "arith.constant"() <{value = 64 : index}> : () -> index
    %6 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
    %7 = "arith.constant"() <{value = 34 : i8}> : () -> i8
    %8 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %9 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x64xf16>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg4: index):
      "scf.for"(%0, %5, %1) ({
      ^bb0(%arg5: index):
        "memref.store"(%6, %9, %arg4, %arg5) : (f16, memref<8x64xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %10 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32x16xi8>
    "scf.for"(%0, %4, %1) ({
    ^bb0(%arg2: index):
      "scf.for"(%0, %3, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%7, %10, %arg2, %arg3) : (i8, memref<32x16xi8>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %11 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x16xf32>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg0: index):
      "scf.for"(%0, %3, %1) ({
      ^bb0(%arg1: index):
        "memref.store"(%8, %11, %arg0, %arg1) : (f32, memref<8x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %12 = "func.call"(%9, %10, %11) <{callee = @test}> : (memref<8x64xf16>, memref<32x16xi8>, memref<8x16xf32>) -> memref<8x16xf32>
    %13 = "memref.cast"(%12) : (memref<8x16xf32>) -> memref<*xf32>
    "func.call"(%13) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%9) : (memref<8x64xf16>) -> ()
    "memref.dealloc"(%10) : (memref<32x16xi8>) -> ()
    "memref.dealloc"(%11) : (memref<8x16xf32>) -> ()
    "memref.dealloc"(%12) : (memref<8x16xf32>) -> ()
    "func.return"() : () -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept xevm_dialect_cover_1 {
            input: r#"module @gemm attributes {gpu.container_module} {
  gpu.module @kernel {
    // - Sets of `matrix_mad` intrinsics can differ based on device's *minimal* supported sub-group size.
    //   The *minimum supported* sub-group size should be used to call `matrix_mad` intrinsics.
    // https://registry.khronos.org/OpenCL/extensions/intel/cl_intel_subgroup_matrix_multiply_accumulate.html

    gpu.func @block_dpas(%a: !llvm.ptr<1>, %b: !llvm.ptr<1>, %c: !llvm.ptr<1>) kernel {
      %base_width_a = arith.constant 32 : i32
      %base_height_a = arith.constant 8 : i32
      %base_pitch_a = arith.constant 32 : i32
      %x = arith.constant 0 : i32
      %y = arith.constant 0 : i32
      %loaded_a = xevm.blockload2d %a, %base_width_a, %base_height_a, %base_pitch_a, %x, %y
          <{elem_size_in_bits=16 : i32, tile_width=16 : i32, tile_height=8 : i32, v_blocks=1 : i32,
            transpose=false, pack_register=false}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>

      %base_width_b = arith.constant 32 : i32
      %base_height_b = arith.constant 16 : i32
      %base_pitch_b = arith.constant 32 : i32
      %loaded_b1 = xevm.blockload2d %b, %base_width_b, %base_height_b, %base_pitch_b, %x, %y
          <{elem_size_in_bits=16 : i32, tile_width=16 : i32, tile_height=16 : i32, v_blocks=1 : i32,
            transpose=false, pack_register=false}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<16xi16>
      %loaded_b_casted = vector.bitcast %loaded_b1 : vector<16xi16> to vector<8xi32>

      %base_width_c = arith.constant 64 : i32
      %base_height_c = arith.constant 8 : i32
      %base_pitch_c = arith.constant 64 : i32
      %loaded_c = xevm.blockload2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y
          <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32, v_blocks=1 : i32,
            transpose=false, pack_register=false}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>

      %loaded_c_casted = vector.bitcast %loaded_c : vector<8xi32> to vector<8xf32>
      %c_result = xevm.mma %loaded_a, %loaded_b_casted, %loaded_c_casted
          {shape=<m=8, n=16, k=16>, types=<d=f32, a=f16, b=f16, c=f32>}
          : (vector<8xi16>, vector<8xi32>, vector<8xf32>) -> vector<8xf32>
      %c_result_casted = vector.bitcast %c_result : vector<8xf32> to vector<8xi32>

      xevm.blockstore2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %c_result_casted
          <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32}>
          : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
      gpu.return
    }
  }

  func.func @test(%a : memref<8x16xf16>, %b : memref<16x16xf16>, %c : memref<8x16xf32>) -> memref<8x16xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index

    %memref_a = gpu.alloc() : memref<8x16xf16>
    gpu.memcpy %memref_a, %a : memref<8x16xf16>, memref<8x16xf16>
    %a_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_a : memref<8x16xf16> -> index
    %a_ptr_as_i64 = arith.index_cast %a_ptr_as_idx : index to i64
    %a_ptr = llvm.inttoptr %a_ptr_as_i64 : i64 to !llvm.ptr
    %a_ptr_casted = llvm.addrspacecast %a_ptr : !llvm.ptr to !llvm.ptr<1>

    %memref_b = gpu.alloc() : memref<16x16xf16>
    gpu.memcpy %memref_b, %b : memref<16x16xf16>, memref<16x16xf16>
    %b_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_b : memref<16x16xf16> -> index
    %b_ptr_as_i64 = arith.index_cast %b_ptr_as_idx : index to i64
    %b_ptr = llvm.inttoptr %b_ptr_as_i64 : i64 to !llvm.ptr
    %b_ptr_casted = llvm.addrspacecast %b_ptr : !llvm.ptr to !llvm.ptr<1>

    %memref_c = gpu.alloc() : memref<8x16xf32>
    gpu.memcpy %memref_c, %c : memref<8x16xf32>, memref<8x16xf32>
    %c_ptr_as_idx = memref.extract_aligned_pointer_as_index %memref_c : memref<8x16xf32> -> index
    %c_ptr_as_i64 = arith.index_cast %c_ptr_as_idx : index to i64
    %c_ptr = llvm.inttoptr %c_ptr_as_i64 : i64 to !llvm.ptr
    %c_ptr_casted = llvm.addrspacecast %c_ptr : !llvm.ptr to !llvm.ptr<1>

    gpu.launch_func @kernel::@block_dpas blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)
        args(%a_ptr_casted : !llvm.ptr<1>, %b_ptr_casted : !llvm.ptr<1>, %c_ptr_casted : !llvm.ptr<1>)
    gpu.dealloc %memref_a : memref<8x16xf16>
    gpu.dealloc %memref_b : memref<16x16xf16>
    %res = memref.alloc() : memref<8x16xf32>
    gpu.memcpy %res, %memref_c : memref<8x16xf32>, memref<8x16xf32>
    gpu.dealloc %memref_c : memref<8x16xf32>
    return %res : memref<8x16xf32>
  }

  func.func @main() attributes {llvm.emit_c_interface} {
    %A = memref.alloc() : memref<8x16xf16>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index

    scf.for %i = %c0 to %c8 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        %row_idx = arith.index_cast %i : index to i32
        %row = arith.sitofp %row_idx : i32 to f16
        memref.store %row, %A[%i, %j] : memref<8x16xf16>
      }
    }
    %B = memref.alloc() : memref<16x16xf16>
    scf.for %i = %c0 to %c16 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        %col_idx = arith.index_cast %j : index to i32
        %col = arith.sitofp %col_idx : i32 to f16
        memref.store %col, %B[%i, %j] : memref<16x16xf16>
      }
    }

    %C = memref.alloc() : memref<8x16xf32>
    %c0_f16 = arith.constant 0.0 : f32
    scf.for %i = %c0 to %c8 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        memref.store %c0_f16, %C[%i, %j] : memref<8x16xf32>
      }
    }

    %C_res = call @test(%A, %B, %C) : (memref<8x16xf16>, memref<16x16xf16>, memref<8x16xf32>) -> memref<8x16xf32>
    %C_cast = memref.cast %C_res : memref<8x16xf32> to memref<*xf32>
    %A_cast = memref.cast %A : memref<8x16xf16> to memref<*xf16>
    call @printMemrefF32(%C_cast) : (memref<*xf32>) -> ()


    memref.dealloc %A : memref<8x16xf16>
    memref.dealloc %B : memref<16x16xf16>
    memref.dealloc %C : memref<8x16xf32>
    memref.dealloc %C_res : memref<8x16xf32>
    return
  }
  func.func private @printMemrefF16(%ptr : memref<*xf16>) attributes { llvm.emit_c_interface }
  func.func private @printMemrefF32(%ptr : memref<*xf32>) attributes { llvm.emit_c_interface }

}
"#,
            custom: r#"module @gemm attributes {gpu.container_module} {
  gpu.module @kernel {
    gpu.func @block_dpas(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<1>, %arg2: !llvm.ptr<1>) kernel {
      %c32_i32 = arith.constant 32 : i32
      %c8_i32 = arith.constant 8 : i32
      %c32_i32_0 = arith.constant 32 : i32
      %c0_i32 = arith.constant 0 : i32
      %c0_i32_1 = arith.constant 0 : i32
      %0 = xevm.blockload2d %arg0, %c32_i32, %c8_i32, %c32_i32_0, %c0_i32, %c0_i32_1 <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
      %c32_i32_2 = arith.constant 32 : i32
      %c16_i32 = arith.constant 16 : i32
      %c32_i32_3 = arith.constant 32 : i32
      %1 = xevm.blockload2d %arg1, %c32_i32_2, %c16_i32, %c32_i32_3, %c0_i32, %c0_i32_1 <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 16 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<16xi16>
      %2 = vector.bitcast %1 : vector<16xi16> to vector<8xi32>
      %c64_i32 = arith.constant 64 : i32
      %c8_i32_4 = arith.constant 8 : i32
      %c64_i32_5 = arith.constant 64 : i32
      %3 = xevm.blockload2d %arg2, %c64_i32, %c8_i32_4, %c64_i32_5, %c0_i32, %c0_i32_1 <{elem_size_in_bits = 32 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
      %4 = vector.bitcast %3 : vector<8xi32> to vector<8xf32>
      %5 = xevm.mma %0, %2, %4 {shape = <m = 8, n = 16, k = 16>, types = <d = f32, a = f16, b = f16, c = f32>} : (vector<8xi16>, vector<8xi32>, vector<8xf32>) -> vector<8xf32>
      %6 = vector.bitcast %5 : vector<8xf32> to vector<8xi32>
      xevm.blockstore2d %arg2, %c64_i32, %c8_i32_4, %c64_i32_5, %c0_i32, %c0_i32_1, %6 <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
      gpu.return
    }
  }
  func.func @test(%arg0: memref<8x16xf16>, %arg1: memref<16x16xf16>, %arg2: memref<8x16xf32>) -> memref<8x16xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %memref = gpu.alloc  () : memref<8x16xf16>
    gpu.memcpy  %memref, %arg0 : memref<8x16xf16>, memref<8x16xf16>
    %intptr = memref.extract_aligned_pointer_as_index %memref : memref<8x16xf16> -> index
    %0 = arith.index_cast %intptr : index to i64
    %1 = llvm.inttoptr %0 : i64 to !llvm.ptr
    %2 = llvm.addrspacecast %1 : !llvm.ptr to !llvm.ptr<1>
    %memref_0 = gpu.alloc  () : memref<16x16xf16>
    gpu.memcpy  %memref_0, %arg1 : memref<16x16xf16>, memref<16x16xf16>
    %intptr_1 = memref.extract_aligned_pointer_as_index %memref_0 : memref<16x16xf16> -> index
    %3 = arith.index_cast %intptr_1 : index to i64
    %4 = llvm.inttoptr %3 : i64 to !llvm.ptr
    %5 = llvm.addrspacecast %4 : !llvm.ptr to !llvm.ptr<1>
    %memref_2 = gpu.alloc  () : memref<8x16xf32>
    gpu.memcpy  %memref_2, %arg2 : memref<8x16xf32>, memref<8x16xf32>
    %intptr_3 = memref.extract_aligned_pointer_as_index %memref_2 : memref<8x16xf32> -> index
    %6 = arith.index_cast %intptr_3 : index to i64
    %7 = llvm.inttoptr %6 : i64 to !llvm.ptr
    %8 = llvm.addrspacecast %7 : !llvm.ptr to !llvm.ptr<1>
    gpu.launch_func  @kernel::@block_dpas blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)  args(%2 : !llvm.ptr<1>, %5 : !llvm.ptr<1>, %8 : !llvm.ptr<1>)
    gpu.dealloc  %memref : memref<8x16xf16>
    gpu.dealloc  %memref_0 : memref<16x16xf16>
    %alloc = memref.alloc() : memref<8x16xf32>
    gpu.memcpy  %alloc, %memref_2 : memref<8x16xf32>, memref<8x16xf32>
    gpu.dealloc  %memref_2 : memref<8x16xf32>
    return %alloc : memref<8x16xf32>
  }
  func.func @main() attributes {llvm.emit_c_interface} {
    %alloc = memref.alloc() : memref<8x16xf16>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    scf.for %arg0 = %c0 to %c8 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        %1 = arith.index_cast %arg0 : index to i32
        %2 = arith.sitofp %1 : i32 to f16
        memref.store %2, %alloc[%arg0, %arg1] : memref<8x16xf16>
      }
    }
    %alloc_0 = memref.alloc() : memref<16x16xf16>
    scf.for %arg0 = %c0 to %c16 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        %1 = arith.index_cast %arg1 : index to i32
        %2 = arith.sitofp %1 : i32 to f16
        memref.store %2, %alloc_0[%arg0, %arg1] : memref<16x16xf16>
      }
    }
    %alloc_1 = memref.alloc() : memref<8x16xf32>
    %cst = arith.constant 0.000000e+00 : f32
    scf.for %arg0 = %c0 to %c8 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %cst, %alloc_1[%arg0, %arg1] : memref<8x16xf32>
      }
    }
    %0 = call @test(%alloc, %alloc_0, %alloc_1) : (memref<8x16xf16>, memref<16x16xf16>, memref<8x16xf32>) -> memref<8x16xf32>
    %cast = memref.cast %0 : memref<8x16xf32> to memref<*xf32>
    %cast_2 = memref.cast %alloc : memref<8x16xf16> to memref<*xf16>
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %alloc : memref<8x16xf16>
    memref.dealloc %alloc_0 : memref<16x16xf16>
    memref.dealloc %alloc_1 : memref<8x16xf32>
    memref.dealloc %0 : memref<8x16xf32>
    return
  }
  func.func private @printMemrefF16(memref<*xf16>) attributes {llvm.emit_c_interface}
  func.func private @printMemrefF32(memref<*xf32>) attributes {llvm.emit_c_interface}
}

"#,
            generic: r#""builtin.module"() <{sym_name = "gemm"}> ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<1>, !llvm.ptr<1>) -> (), kernel}> ({
    ^bb0(%arg9: !llvm.ptr<1>, %arg10: !llvm.ptr<1>, %arg11: !llvm.ptr<1>):
      %33 = "arith.constant"() <{value = 32 : i32}> : () -> i32
      %34 = "arith.constant"() <{value = 8 : i32}> : () -> i32
      %35 = "arith.constant"() <{value = 32 : i32}> : () -> i32
      %36 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %37 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %38 = "xevm.blockload2d"(%arg9, %33, %34, %35, %36, %37) <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
      %39 = "arith.constant"() <{value = 32 : i32}> : () -> i32
      %40 = "arith.constant"() <{value = 16 : i32}> : () -> i32
      %41 = "arith.constant"() <{value = 32 : i32}> : () -> i32
      %42 = "xevm.blockload2d"(%arg10, %39, %40, %41, %36, %37) <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 16 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<16xi16>
      %43 = "vector.bitcast"(%42) : (vector<16xi16>) -> vector<8xi32>
      %44 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      %45 = "arith.constant"() <{value = 8 : i32}> : () -> i32
      %46 = "arith.constant"() <{value = 64 : i32}> : () -> i32
      %47 = "xevm.blockload2d"(%arg11, %44, %45, %46, %36, %37) <{elem_size_in_bits = 32 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
      %48 = "vector.bitcast"(%47) : (vector<8xi32>) -> vector<8xf32>
      %49 = "xevm.mma"(%38, %43, %48) <{shape = #xevm.mma_shape<m = 8, n = 16, k = 16>, types = #xevm.mma_types<d = f32, a = f16, b = f16, c = f32>}> : (vector<8xi16>, vector<8xi32>, vector<8xf32>) -> vector<8xf32>
      %50 = "vector.bitcast"(%49) : (vector<8xf32>) -> vector<8xi32>
      "xevm.blockstore2d"(%arg11, %44, %45, %46, %36, %37, %50) <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "block_dpas"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8x16xf16>, memref<16x16xf16>, memref<8x16xf32>) -> memref<8x16xf32>, sym_name = "test"}> ({
  ^bb0(%arg6: memref<8x16xf16>, %arg7: memref<16x16xf16>, %arg8: memref<8x16xf32>):
    %15 = "arith.constant"() <{value = 1 : index}> : () -> index
    %16 = "arith.constant"() <{value = 16 : index}> : () -> index
    %17 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<8x16xf16>
    "gpu.memcpy"(%17, %arg6) : (memref<8x16xf16>, memref<8x16xf16>) -> ()
    %18 = "memref.extract_aligned_pointer_as_index"(%17) : (memref<8x16xf16>) -> index
    %19 = "arith.index_cast"(%18) : (index) -> i64
    %20 = "llvm.inttoptr"(%19) : (i64) -> !llvm.ptr
    %21 = "llvm.addrspacecast"(%20) : (!llvm.ptr) -> !llvm.ptr<1>
    %22 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<16x16xf16>
    "gpu.memcpy"(%22, %arg7) : (memref<16x16xf16>, memref<16x16xf16>) -> ()
    %23 = "memref.extract_aligned_pointer_as_index"(%22) : (memref<16x16xf16>) -> index
    %24 = "arith.index_cast"(%23) : (index) -> i64
    %25 = "llvm.inttoptr"(%24) : (i64) -> !llvm.ptr
    %26 = "llvm.addrspacecast"(%25) : (!llvm.ptr) -> !llvm.ptr<1>
    %27 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<8x16xf32>
    "gpu.memcpy"(%27, %arg8) : (memref<8x16xf32>, memref<8x16xf32>) -> ()
    %28 = "memref.extract_aligned_pointer_as_index"(%27) : (memref<8x16xf32>) -> index
    %29 = "arith.index_cast"(%28) : (index) -> i64
    %30 = "llvm.inttoptr"(%29) : (i64) -> !llvm.ptr
    %31 = "llvm.addrspacecast"(%30) : (!llvm.ptr) -> !llvm.ptr<1>
    "gpu.launch_func"(%15, %15, %15, %16, %15, %15, %21, %26, %31) <{kernel = @kernel::@block_dpas, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 3, 0>}> : (index, index, index, index, index, index, !llvm.ptr<1>, !llvm.ptr<1>, !llvm.ptr<1>) -> ()
    "gpu.dealloc"(%17) : (memref<8x16xf16>) -> ()
    "gpu.dealloc"(%22) : (memref<16x16xf16>) -> ()
    %32 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x16xf32>
    "gpu.memcpy"(%32, %27) : (memref<8x16xf32>, memref<8x16xf32>) -> ()
    "gpu.dealloc"(%27) : (memref<8x16xf32>) -> ()
    "func.return"(%32) : (memref<8x16xf32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x16xf16>
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "arith.constant"() <{value = 8 : index}> : () -> index
    %4 = "arith.constant"() <{value = 16 : index}> : () -> index
    "scf.for"(%1, %3, %2) ({
    ^bb0(%arg4: index):
      "scf.for"(%1, %4, %2) ({
      ^bb0(%arg5: index):
        %13 = "arith.index_cast"(%arg4) : (index) -> i32
        %14 = "arith.sitofp"(%13) : (i32) -> f16
        "memref.store"(%14, %0, %arg4, %arg5) : (f16, memref<8x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    "scf.for"(%1, %4, %2) ({
    ^bb0(%arg2: index):
      "scf.for"(%1, %4, %2) ({
      ^bb0(%arg3: index):
        %11 = "arith.index_cast"(%arg3) : (index) -> i32
        %12 = "arith.sitofp"(%11) : (i32) -> f16
        "memref.store"(%12, %5, %arg2, %arg3) : (f16, memref<16x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %6 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x16xf32>
    %7 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "scf.for"(%1, %3, %2) ({
    ^bb0(%arg0: index):
      "scf.for"(%1, %4, %2) ({
      ^bb0(%arg1: index):
        "memref.store"(%7, %6, %arg0, %arg1) : (f32, memref<8x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %8 = "func.call"(%0, %5, %6) <{callee = @test}> : (memref<8x16xf16>, memref<16x16xf16>, memref<8x16xf32>) -> memref<8x16xf32>
    %9 = "memref.cast"(%8) : (memref<8x16xf32>) -> memref<*xf32>
    %10 = "memref.cast"(%0) : (memref<8x16xf16>) -> memref<*xf16>
    "func.call"(%9) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%0) : (memref<8x16xf16>) -> ()
    "memref.dealloc"(%5) : (memref<16x16xf16>) -> ()
    "memref.dealloc"(%6) : (memref<8x16xf32>) -> ()
    "memref.dealloc"(%8) : (memref<8x16xf32>) -> ()
    "func.return"() : () -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (memref<*xf16>) -> (), sym_name = "printMemrefF16", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept xevm_dialect_cover_2 {
            input: r#"// Round trip test for xevm.truncf followed by xevm.extf.
// Each of the 16 lanes owns a vector<16xf16>, truncates it to f8 (E4M3FN) with
// xevm.truncf and extends it back to f16 with xevm.extf. The integers 1..16 are
// exactly representable in f8E4M3FN, so the round trip must reproduce the input.
module @roundtrip attributes {gpu.container_module} {

  gpu.module @kernel {
    gpu.func @truncf_extf_roundtrip(%ptr: !llvm.ptr<1>) kernel {
      // Each lane processes 16 contiguous f16 values: lane L owns [L*16, L*16+16).
      %lane = gpu.lane_id
      %lane_i64 = arith.index_cast %lane : index to i64
      %c16 = arith.constant 16 : i64
      %offset = arith.muli %lane_i64, %c16 : i64
      %lane_ptr = llvm.getelementptr %ptr[%offset]
          : (!llvm.ptr<1>, i64) -> !llvm.ptr<1>, f16
      %vec = llvm.load %lane_ptr : !llvm.ptr<1> -> vector<16xf16>
      // f16 -> f8 (E4M3FN) -> f16 round trip.
      %trunc = xevm.truncf %vec { src_etype = f16, dst_etype = f8 }
          : (vector<16xf16>) -> vector<16xi8>
      %ext = xevm.extf %trunc { src_etype = f8, dst_etype = f16 }
          : (vector<16xi8>) -> vector<16xf16>
      llvm.store %ext, %lane_ptr : vector<16xf16>, !llvm.ptr<1>
      gpu.return
    }
  }

  func.func @test(%src : memref<16x16xf16>) -> memref<16x16xf16> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %memref_0 = gpu.alloc() : memref<16x16xf16>
    gpu.memcpy %memref_0, %src : memref<16x16xf16>, memref<16x16xf16>
    %0 = memref.extract_aligned_pointer_as_index %memref_0 : memref<16x16xf16> -> index
    %1 = arith.index_cast %0 : index to i64
    %2 = llvm.inttoptr %1 : i64 to !llvm.ptr
    %src_casted = llvm.addrspacecast %2 : !llvm.ptr to !llvm.ptr<1>
    gpu.launch_func @kernel::@truncf_extf_roundtrip blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)
        args(%src_casted : !llvm.ptr<1>)
    %dst = memref.alloc() : memref<16x16xf16>
    gpu.memcpy %dst, %memref_0 : memref<16x16xf16>, memref<16x16xf16>
    gpu.dealloc %memref_0 : memref<16x16xf16>
    return %dst : memref<16x16xf16>
  }

  func.func @main() attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c1_i32 = arith.constant 1 : i32

    // Fill row L with the value (L + 1), exactly representable in f8E4M3FN.
    %A = memref.alloc() : memref<16x16xf16>
    scf.for %i = %c0 to %c16 step %c1 {
      %i_i32 = arith.index_cast %i : index to i32
      %v_i32 = arith.addi %i_i32, %c1_i32 : i32
      %v = arith.sitofp %v_i32 : i32 to f16
      scf.for %j = %c0 to %c16 step %c1 {
        memref.store %v, %A[%i, %j] : memref<16x16xf16>
      }
    }

    %B = call @test(%A) : (memref<16x16xf16>) -> memref<16x16xf16>

    // Convert the f16 result to f32 so it can be printed with printMemrefF32.
    %Bf32 = memref.alloc() : memref<16x16xf32>
    scf.for %i = %c0 to %c16 step %c1 {
      scf.for %j = %c0 to %c16 step %c1 {
        %v = memref.load %B[%i, %j] : memref<16x16xf16>
        %vf = arith.extf %v : f16 to f32
        memref.store %vf, %Bf32[%i, %j] : memref<16x16xf32>
      }
    }
    %B_cast = memref.cast %Bf32 : memref<16x16xf32> to memref<*xf32>
    call @printMemrefF32(%B_cast) : (memref<*xf32>) -> ()

    memref.dealloc %A : memref<16x16xf16>
    memref.dealloc %B : memref<16x16xf16>
    memref.dealloc %Bf32 : memref<16x16xf32>
    return
  }
  func.func private @printMemrefF32(%ptr : memref<*xf32>) attributes { llvm.emit_c_interface }
}
"#,
            custom: r#"module @roundtrip attributes {gpu.container_module} {
  gpu.module @kernel {
    gpu.func @truncf_extf_roundtrip(%arg0: !llvm.ptr<1>) kernel {
      %0 = gpu.lane_id
      %1 = arith.index_cast %0 : index to i64
      %c16_i64 = arith.constant 16 : i64
      %2 = arith.muli %1, %c16_i64 : i64
      %3 = llvm.getelementptr %arg0[%2] : (!llvm.ptr<1>, i64) -> !llvm.ptr<1>, f16
      %4 = llvm.load %3 : !llvm.ptr<1> -> vector<16xf16>
      %5 = xevm.truncf %4 {src_etype = f16, dst_etype = f8} : (vector<16xf16>) -> vector<16xi8>
      %6 = xevm.extf %5 {src_etype = f8, dst_etype = f16} : (vector<16xi8>) -> vector<16xf16>
      llvm.store %6, %3 : vector<16xf16>, !llvm.ptr<1>
      gpu.return
    }
  }
  func.func @test(%arg0: memref<16x16xf16>) -> memref<16x16xf16> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %memref = gpu.alloc  () : memref<16x16xf16>
    gpu.memcpy  %memref, %arg0 : memref<16x16xf16>, memref<16x16xf16>
    %intptr = memref.extract_aligned_pointer_as_index %memref : memref<16x16xf16> -> index
    %0 = arith.index_cast %intptr : index to i64
    %1 = llvm.inttoptr %0 : i64 to !llvm.ptr
    %2 = llvm.addrspacecast %1 : !llvm.ptr to !llvm.ptr<1>
    gpu.launch_func  @kernel::@truncf_extf_roundtrip blocks in (%c1, %c1, %c1) threads in (%c16, %c1, %c1)  args(%2 : !llvm.ptr<1>)
    %alloc = memref.alloc() : memref<16x16xf16>
    gpu.memcpy  %alloc, %memref : memref<16x16xf16>, memref<16x16xf16>
    gpu.dealloc  %memref : memref<16x16xf16>
    return %alloc : memref<16x16xf16>
  }
  func.func @main() attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c1_i32 = arith.constant 1 : i32
    %alloc = memref.alloc() : memref<16x16xf16>
    scf.for %arg0 = %c0 to %c16 step %c1 {
      %1 = arith.index_cast %arg0 : index to i32
      %2 = arith.addi %1, %c1_i32 : i32
      %3 = arith.sitofp %2 : i32 to f16
      scf.for %arg1 = %c0 to %c16 step %c1 {
        memref.store %3, %alloc[%arg0, %arg1] : memref<16x16xf16>
      }
    }
    %0 = call @test(%alloc) : (memref<16x16xf16>) -> memref<16x16xf16>
    %alloc_0 = memref.alloc() : memref<16x16xf32>
    scf.for %arg0 = %c0 to %c16 step %c1 {
      scf.for %arg1 = %c0 to %c16 step %c1 {
        %1 = memref.load %0[%arg0, %arg1] : memref<16x16xf16>
        %2 = arith.extf %1 : f16 to f32
        memref.store %2, %alloc_0[%arg0, %arg1] : memref<16x16xf32>
      }
    }
    %cast = memref.cast %alloc_0 : memref<16x16xf32> to memref<*xf32>
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %alloc : memref<16x16xf16>
    memref.dealloc %0 : memref<16x16xf16>
    memref.dealloc %alloc_0 : memref<16x16xf32>
    return
  }
  func.func private @printMemrefF32(memref<*xf32>) attributes {llvm.emit_c_interface}
}

"#,
            generic: r#""builtin.module"() <{sym_name = "roundtrip"}> ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (!llvm.ptr<1>) -> (), kernel}> ({
    ^bb0(%arg5: !llvm.ptr<1>):
      %21 = "gpu.lane_id"() : () -> index
      %22 = "arith.index_cast"(%21) : (index) -> i64
      %23 = "arith.constant"() <{value = 16 : i64}> : () -> i64
      %24 = "arith.muli"(%22, %23) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %25 = "llvm.getelementptr"(%arg5, %24) <{elem_type = f16, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr<1>, i64) -> !llvm.ptr<1>
      %26 = "llvm.load"(%25) <{ordering = 0 : i64}> : (!llvm.ptr<1>) -> vector<16xf16>
      %27 = "xevm.truncf"(%26) <{dst_etype = #xevm<dst_etype dst_etype = f8>, src_etype = #xevm<src_etype src_etype = f16>}> : (vector<16xf16>) -> vector<16xi8>
      %28 = "xevm.extf"(%27) <{dst_etype = #xevm<ext_dst_etype dst_etype = f16>, src_etype = #xevm<ext_src_etype src_etype = f8>}> : (vector<16xi8>) -> vector<16xf16>
      "llvm.store"(%28, %25) <{ordering = 0 : i64}> : (vector<16xf16>, !llvm.ptr<1>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "truncf_extf_roundtrip"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16x16xf16>) -> memref<16x16xf16>, sym_name = "test"}> ({
  ^bb0(%arg4: memref<16x16xf16>):
    %13 = "arith.constant"() <{value = 1 : index}> : () -> index
    %14 = "arith.constant"() <{value = 16 : index}> : () -> index
    %15 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<16x16xf16>
    "gpu.memcpy"(%15, %arg4) : (memref<16x16xf16>, memref<16x16xf16>) -> ()
    %16 = "memref.extract_aligned_pointer_as_index"(%15) : (memref<16x16xf16>) -> index
    %17 = "arith.index_cast"(%16) : (index) -> i64
    %18 = "llvm.inttoptr"(%17) : (i64) -> !llvm.ptr
    %19 = "llvm.addrspacecast"(%18) : (!llvm.ptr) -> !llvm.ptr<1>
    "gpu.launch_func"(%13, %13, %13, %14, %13, %13, %19) <{kernel = @kernel::@truncf_extf_roundtrip, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 0>}> : (index, index, index, index, index, index, !llvm.ptr<1>) -> ()
    %20 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    "gpu.memcpy"(%20, %15) : (memref<16x16xf16>, memref<16x16xf16>) -> ()
    "gpu.dealloc"(%15) : (memref<16x16xf16>) -> ()
    "func.return"(%20) : (memref<16x16xf16>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 16 : index}> : () -> index
    %3 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf16>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg2: index):
      %10 = "arith.index_cast"(%arg2) : (index) -> i32
      %11 = "arith.addi"(%10, %3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %12 = "arith.sitofp"(%11) : (i32) -> f16
      "scf.for"(%0, %2, %1) ({
      ^bb0(%arg3: index):
        "memref.store"(%12, %4, %arg2, %arg3) : (f16, memref<16x16xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %5 = "func.call"(%4) <{callee = @test}> : (memref<16x16xf16>) -> memref<16x16xf16>
    %6 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<16x16xf32>
    "scf.for"(%0, %2, %1) ({
    ^bb0(%arg0: index):
      "scf.for"(%0, %2, %1) ({
      ^bb0(%arg1: index):
        %8 = "memref.load"(%5, %arg0, %arg1) : (memref<16x16xf16>, index, index) -> f16
        %9 = "arith.extf"(%8) : (f16) -> f32
        "memref.store"(%9, %6, %arg0, %arg1) : (f32, memref<16x16xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %7 = "memref.cast"(%6) : (memref<16x16xf32>) -> memref<*xf32>
    "func.call"(%7) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%4) : (memref<16x16xf16>) -> ()
    "memref.dealloc"(%5) : (memref<16x16xf16>) -> ()
    "memref.dealloc"(%6) : (memref<16x16xf32>) -> ()
    "func.return"() : () -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept xevm_dialect_cover_3 {
            input: r#"func.func @memfence() {
  xevm.memfence <{addrspace=#xevm.addr_space<global>, scope=#xevm.mem_scope<workgroup>}>
  return
}
"#,
            custom: r#"module {
  func.func @memfence() {
    xevm.memfence <{addrspace = #xevm.addr_space<global>, scope = #xevm.mem_scope<workgroup>}>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "memfence"}> ({
    "xevm.memfence"() <{addrspace = #xevm.addr_space<global>, scope = #xevm.mem_scope<workgroup>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xevm_dialect_cover_4 {
            input: r#"func.func @blockstore(%ptr: !llvm.ptr<1>, %value: vector<4xi32>) {
  xevm.blockstore %ptr, %value : (!llvm.ptr<1>, vector<4xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @blockstore(%arg0: !llvm.ptr<1>, %arg1: vector<4xi32>) {
    xevm.blockstore %arg0, %arg1  : (!llvm.ptr<1>, vector<4xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, vector<4xi32>) -> (), sym_name = "blockstore"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: vector<4xi32>):
    "xevm.blockstore"(%arg0, %arg1) : (!llvm.ptr<1>, vector<4xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xevm_dialect_cover_5 {
            input: r#"func.func @prefetch(%ptr: !llvm.ptr<1>) {
  xevm.prefetch %ptr <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>)
  return
}
"#,
            custom: r#"module {
  func.func @prefetch(%arg0: !llvm.ptr<1>) {
    xevm.prefetch %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "prefetch"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    "xevm.prefetch"(%arg0) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xevm_dialect_cover_6 {
            input: r#"llvm.func @blockload_scalar(%ptr: !llvm.ptr<3>) -> i8 {
  %loaded_a = xevm.blockload %ptr <{cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> i8
  llvm.return %loaded_a : i8
}
"#,
            custom: r#"module {
  llvm.func @blockload_scalar(%arg0: !llvm.ptr<3>) -> i8 {
    %0 = xevm.blockload %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> i8
    llvm.return %0 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i8 (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "blockload_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "xevm.blockload"(%arg0) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> i8
    "llvm.return"(%0) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xevm_dialect_cover_7 {
            input: r#"func.func @blockprefetch2d(%ptr: !llvm.ptr<1>, %base_width: i32, %base_height: i32,
  %base_pitch: i32, %x: i32, %y: i32) {
  xevm.blockprefetch2d %ptr, %base_width, %base_height, %base_pitch, %x, %y <{elem_size_in_bits=8 : i32,
    tile_width=32 : i32, tile_height=8 : i32, v_blocks=1 : i32,
    cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
  return
}
"#,
            custom: r#"module {
  func.func @blockprefetch2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    xevm.blockprefetch2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> (), sym_name = "blockprefetch2d"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "xevm.blockprefetch2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
