//! The `xegpu` dialect, as upstream's `XeGPUOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod _types;
pub use _types::*;
mod alloc_nbarrier;
pub use alloc_nbarrier::*;
mod atomic_rmw;
pub use atomic_rmw::*;
mod convert_layout;
pub use convert_layout::*;
mod create_mem_desc;
pub use create_mem_desc::*;
mod create_nd_tdesc;
pub use create_nd_tdesc::*;
mod dpas;
pub use dpas::*;
mod dpas_mx;
pub use dpas_mx::*;
mod fence;
pub use fence::*;
mod init_nbarrier;
pub use init_nbarrier::*;
mod load;
pub use load::*;
mod load_matrix;
pub use load_matrix::*;
mod load_nd;
pub use load_nd::*;
mod nbarrier_arrive;
pub use nbarrier_arrive::*;
mod nbarrier_wait;
pub use nbarrier_wait::*;
mod prefetch;
pub use prefetch::*;
mod prefetch_nd;
pub use prefetch_nd::*;
mod store;
pub use store::*;
mod store_matrix;
pub use store_matrix::*;
mod store_nd;
pub use store_nd::*;
mod truncf;
pub use truncf::*;

/// The `xegpu` dialect.
#[mlir::dialect(
    "xegpu",
    ops = [
        AllocNbarrierOp<'a>,
        AtomicRMWOp<'a>,
        ConvertLayoutOp<'a>,
        CreateMemDescOp<'a>,
        CreateNdDescOp<'a>,
        DpasMxOp<'a>,
        DpasOp<'a>,
        FenceOp<'a>,
        InitNbarrierOp<'a>,
        LoadGatherOp<'a>,
        LoadMatrixOp<'a>,
        LoadNdOp<'a>,
        NbarrierArriveOp<'a>,
        NbarrierWaitOp<'a>,
        PrefetchNdOp<'a>,
        PrefetchOp<'a>,
        StoreMatrixOp<'a>,
        StoreNdOp<'a>,
        StoreScatterOp<'a>,
        TruncfOp<'a>
    ],
    verifier
)]
pub enum XegpuDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _verify;
pub(crate) use _verify::XeGpu as Rules;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept xegpu_combined_0 {
            input: r#"gpu.module @test {
func.func @load_gather_with_coalesce_chunksize(%arg0: memref<8x16xf16>, %arg1: memref<256xf16>, %arg2: memref<8x16xf32>) {
  %c0 = arith.constant 0 : index
  %0 = xegpu.create_nd_tdesc %arg0 : memref<8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
  %1 = xegpu.load_nd %0[0, 0]  : !xegpu.tensor_desc<8x16xf16> -> vector<8x16xf16>
  %offset = arith.constant dense<0> : vector<16x16xindex>
  %mask = arith.constant dense<true> : vector<16x16xi1>
  %3 = xegpu.load %arg1[%offset], %mask
      : memref<256xf16>, vector<16x16xindex>, vector<16x16xi1> -> vector<16x16xf16>
  %4 = vector.transpose %3, [1, 0] : vector<16x16xf16> to vector<16x16xf16>
  %5 = xegpu.dpas %1, %4 : vector<8x16xf16>, vector<16x16xf16> -> vector<8x16xf32>
  %6 = xegpu.create_nd_tdesc %arg2 : memref<8x16xf32> -> !xegpu.tensor_desc<8x16xf32>
  xegpu.store_nd %5, %6[0, 0]  : vector<8x16xf32>, !xegpu.tensor_desc<8x16xf32>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @load_gather_with_coalesce_chunksize(%arg0: memref<8x16xf16>, %arg1: memref<256xf16>, %arg2: memref<8x16xf32>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
      %1 = xegpu.load_nd %0[0, 0]  : !xegpu.tensor_desc<8x16xf16> -> vector<8x16xf16>
      %cst = arith.constant dense<0> : vector<16x16xindex>
      %cst_0 = arith.constant dense<true> : vector<16x16xi1>
      %2 = xegpu.load %arg1[%cst], %cst_0  : memref<256xf16>, vector<16x16xindex>, vector<16x16xi1> -> vector<16x16xf16>
      %3 = vector.transpose %2, [1, 0] : vector<16x16xf16> to vector<16x16xf16>
      %4 = xegpu.dpas %1, %3 : vector<8x16xf16>, vector<16x16xf16> -> vector<8x16xf32>
      %5 = xegpu.create_nd_tdesc %arg2 : memref<8x16xf32> -> !xegpu.tensor_desc<8x16xf32>
      xegpu.store_nd %4, %5[0, 0]  : vector<8x16xf32>, !xegpu.tensor_desc<8x16xf32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<8x16xf16>, memref<256xf16>, memref<8x16xf32>) -> (), sym_name = "load_gather_with_coalesce_chunksize"}> ({
    ^bb0(%arg0: memref<8x16xf16>, %arg1: memref<256xf16>, %arg2: memref<8x16xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf16>) -> !xegpu.tensor_desc<8x16xf16>
      %2 = "xegpu.load_nd"(%1) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<8x16xf16>) -> vector<8x16xf16>
      %3 = "arith.constant"() <{value = dense<0> : vector<16x16xindex>}> : () -> vector<16x16xindex>
      %4 = "arith.constant"() <{value = dense<true> : vector<16x16xi1>}> : () -> vector<16x16xi1>
      %5 = "xegpu.load"(%arg1, %3, %4) : (memref<256xf16>, vector<16x16xindex>, vector<16x16xi1>) -> vector<16x16xf16>
      %6 = "vector.transpose"(%5) <{permutation = array<i64: 1, 0>}> : (vector<16x16xf16>) -> vector<16x16xf16>
      %7 = "xegpu.dpas"(%2, %6) : (vector<8x16xf16>, vector<16x16xf16>) -> vector<8x16xf32>
      %8 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf32>) -> !xegpu.tensor_desc<8x16xf32>
      "xegpu.store_nd"(%7, %8) <{const_offsets = array<i64: 0, 0>}> : (vector<8x16xf32>, !xegpu.tensor_desc<8x16xf32>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_combined_1 {
            input: r#"gpu.module @test {
func.func @load_gather_with_coalesce_chunksize(%arg0: memref<8x16xf16>, %arg1: memref<256xf16>, %arg2: memref<8x16xf32>) {
  %c0 = arith.constant 0 : index
  %0 = xegpu.create_nd_tdesc %arg0 : memref<8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
  %1 = xegpu.load_nd %0[0, 0]  : !xegpu.tensor_desc<8x16xf16> -> vector<8x16xf16>
  %offset = arith.constant dense<0> : vector<16x16xindex>
  %mask = arith.constant dense<true> : vector<16x16xi1>
  %3 = xegpu.load %arg1[%offset], %mask
      : memref<256xf16>, vector<16x16xindex>, vector<16x16xi1> -> vector<16x16xf16>
  %4 = vector.transpose %3, [1, 0] : vector<16x16xf16> to vector<16x16xf16>
  %5 = xegpu.dpas %1, %4 : vector<8x16xf16>, vector<16x16xf16> -> vector<8x16xf32>
  %6 = xegpu.create_nd_tdesc %arg2 : memref<8x16xf32> -> !xegpu.tensor_desc<8x16xf32>
  xegpu.store_nd %5, %6[0, 0]  : vector<8x16xf32>, !xegpu.tensor_desc<8x16xf32>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @load_gather_with_coalesce_chunksize(%arg0: memref<8x16xf16>, %arg1: memref<256xf16>, %arg2: memref<8x16xf32>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
      %1 = xegpu.load_nd %0[0, 0]  : !xegpu.tensor_desc<8x16xf16> -> vector<8x16xf16>
      %cst = arith.constant dense<0> : vector<16x16xindex>
      %cst_0 = arith.constant dense<true> : vector<16x16xi1>
      %2 = xegpu.load %arg1[%cst], %cst_0  : memref<256xf16>, vector<16x16xindex>, vector<16x16xi1> -> vector<16x16xf16>
      %3 = vector.transpose %2, [1, 0] : vector<16x16xf16> to vector<16x16xf16>
      %4 = xegpu.dpas %1, %3 : vector<8x16xf16>, vector<16x16xf16> -> vector<8x16xf32>
      %5 = xegpu.create_nd_tdesc %arg2 : memref<8x16xf32> -> !xegpu.tensor_desc<8x16xf32>
      xegpu.store_nd %4, %5[0, 0]  : vector<8x16xf32>, !xegpu.tensor_desc<8x16xf32>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<8x16xf16>, memref<256xf16>, memref<8x16xf32>) -> (), sym_name = "load_gather_with_coalesce_chunksize"}> ({
    ^bb0(%arg0: memref<8x16xf16>, %arg1: memref<256xf16>, %arg2: memref<8x16xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf16>) -> !xegpu.tensor_desc<8x16xf16>
      %2 = "xegpu.load_nd"(%1) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<8x16xf16>) -> vector<8x16xf16>
      %3 = "arith.constant"() <{value = dense<0> : vector<16x16xindex>}> : () -> vector<16x16xindex>
      %4 = "arith.constant"() <{value = dense<true> : vector<16x16xi1>}> : () -> vector<16x16xi1>
      %5 = "xegpu.load"(%arg1, %3, %4) : (memref<256xf16>, vector<16x16xindex>, vector<16x16xi1>) -> vector<16x16xf16>
      %6 = "vector.transpose"(%5) <{permutation = array<i64: 1, 0>}> : (vector<16x16xf16>) -> vector<16x16xf16>
      %7 = "xegpu.dpas"(%2, %6) : (vector<8x16xf16>, vector<16x16xf16>) -> vector<8x16xf32>
      %8 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xf32>) -> !xegpu.tensor_desc<8x16xf32>
      "xegpu.store_nd"(%7, %8) <{const_offsets = array<i64: 0, 0>}> : (vector<8x16xf32>, !xegpu.tensor_desc<8x16xf32>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_combined_2 {
            input: r#"#a = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>
#b = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>
#c = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>

gpu.module @test_kernel {

  gpu.func @convert_layout(%A: memref<16x16xf16>, %B: memref<16x16xf16>, %C: memref<16x16xf32>) {
    %c0 = arith.constant 0 : index
    %a_tdesc = xegpu.create_nd_tdesc %A : memref<16x16xf16> -> !xegpu.tensor_desc<16x16xf16, #b>
    %b_tdesc = xegpu.create_nd_tdesc %B : memref<16x16xf16> -> !xegpu.tensor_desc<16x16xf16, #b>
    %a = xegpu.load_nd %a_tdesc[0, 0] {layout = #b}: !xegpu.tensor_desc<16x16xf16, #b> -> vector<16x16xf16>
    %b = xegpu.load_nd %b_tdesc[0, 0] {layout = #b}: !xegpu.tensor_desc<16x16xf16, #b> -> vector<16x16xf16>
    %a1 = xegpu.convert_layout %a <{input_layout = #b, target_layout = #a}> : vector<16x16xf16>
    %c = xegpu.dpas %a1, %b {layout_a=#a, layout_b = #b, layout_cd = #c}: vector<16x16xf16>, vector<16x16xf16> -> vector<16x16xf32>
    %c_tdesc = xegpu.create_nd_tdesc %C : memref<16x16xf32> -> !xegpu.tensor_desc<16x16xf32, #c>
    xegpu.store_nd %c, %c_tdesc[0, 0] {layout = #c}: vector<16x16xf32>, !xegpu.tensor_desc<16x16xf32, #c>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_kernel {
    gpu.func @convert_layout(%arg0: memref<16x16xf16>, %arg1: memref<16x16xf16>, %arg2: memref<16x16xf32>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<16x16xf16> -> !xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>>
      %1 = xegpu.create_nd_tdesc %arg1 : memref<16x16xf16> -> !xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>>
      %2 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>}> : !xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>> -> vector<16x16xf16>
      %3 = xegpu.load_nd %1[0, 0] <{layout = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>}> : !xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>> -> vector<16x16xf16>
      %4 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>, target_layout = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>}> : vector<16x16xf16>
      %5 = xegpu.dpas %4, %3 {layout_a = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>, layout_b = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>, layout_cd = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>} : vector<16x16xf16>, vector<16x16xf16> -> vector<16x16xf32>
      %6 = xegpu.create_nd_tdesc %arg2 : memref<16x16xf32> -> !xegpu.tensor_desc<16x16xf32, #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>>
      xegpu.store_nd %5, %6[0, 0] <{layout = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>}> : vector<16x16xf32>, !xegpu.tensor_desc<16x16xf32, #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_kernel"}> ({
    "gpu.func"() <{function_type = (memref<16x16xf16>, memref<16x16xf16>, memref<16x16xf32>) -> ()}> ({
    ^bb0(%arg0: memref<16x16xf16>, %arg1: memref<16x16xf16>, %arg2: memref<16x16xf32>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<16x16xf16>) -> !xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>>
      %2 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<16x16xf16>) -> !xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>>
      %3 = "xegpu.load_nd"(%1) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>}> : (!xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>>) -> vector<16x16xf16>
      %4 = "xegpu.load_nd"(%2) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>}> : (!xegpu.tensor_desc<16x16xf16, #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>>) -> vector<16x16xf16>
      %5 = "xegpu.convert_layout"(%3) <{input_layout = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>, target_layout = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>}> : (vector<16x16xf16>) -> vector<16x16xf16>
      %6 = "xegpu.dpas"(%5, %4) <{layout_a = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>, layout_b = #xegpu.layout<inst_data = [16, 16], lane_layout = [1, 16], lane_data = [16, 1]>, layout_cd = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>}> : (vector<16x16xf16>, vector<16x16xf16>) -> vector<16x16xf32>
      %7 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<16x16xf32>) -> !xegpu.tensor_desc<16x16xf32, #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>>
      "xegpu.store_nd"(%6, %7) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>}> : (vector<16x16xf32>, !xegpu.tensor_desc<16x16xf32, #xegpu.layout<inst_data = [8, 16], lane_layout = [1, 16], lane_data = [8, 1]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "convert_layout"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_0 {
            input: r#"gpu.module @test_distribution {
  gpu.func @create_nd_tdesc(%src: memref<256x128xf32>) {
      %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
  }

  gpu.func @load_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    gpu.return
  }

  gpu.func @store_nd_with_offset(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    xegpu.store_nd %load, %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @prefetch_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    xegpu.prefetch_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @dpas(%a: memref<256x128xf16>, %b: memref<128x256xf16>) {
    %tdesc_a = xegpu.create_nd_tdesc %a : memref<256x128xf16>
      -> !xegpu.tensor_desc<256x128xf16>
    %load_a =  xegpu.load_nd %tdesc_a[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf16>
      -> vector<256x128xf16>
    %tdesc_b = xegpu.create_nd_tdesc %b : memref<128x256xf16>
      -> !xegpu.tensor_desc<128x256xf16>
    %load_b =  xegpu.load_nd %tdesc_b[0, 0] {layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}
      : !xegpu.tensor_desc<128x256xf16>
      -> vector<128x256xf16>
    %dpas = xegpu.dpas %load_a, %load_b
       {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>,
        layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>,
        layout_cd =  #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
    gpu.return
  }

  gpu.func @vector_reduce_dim_1(%src: memref<256x64xf32>) {
    %cst = arith.constant dense<1.0> : vector<256xf32>
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x64xf32>
      -> !xegpu.tensor_desc<256x64xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}
      : !xegpu.tensor_desc<256x64xf32>
      -> vector<256x64xf32>
    %reduce = vector.multi_reduction <add>, %load, %cst [1]
      : vector<256x64xf32> to vector<256xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>
      }> : vector<256xf32>
    gpu.return
  }

  gpu.func @non_splat_constant() {
    %cst_2 = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>,
        target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>
      }> : vector<32x1xindex>    
    gpu.return
  }

  gpu.func @vector_transpose(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order =[0, 1]>}
        : !xegpu.tensor_desc<256x128xf32>
        -> vector<256x128xf32>
    %trans = vector.transpose %load, [1, 0]
    : vector<256x128xf32> to vector<128x256xf32>
    %anchor = xegpu.convert_layout %trans
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>
      }> : vector<128x256xf32>
      gpu.return
  }

  gpu.func @vector_mask_2D() {
    %constant_mask = vector.constant_mask [16, 16] : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @vector_create_mask_2D() {
    %cst16 = arith.constant 16 : index
    %constant_mask = vector.create_mask %cst16, %cst16 : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
    %cst_0 = arith.constant dense<0xFF800000> : vector<256xf32>
    %block_id_x = gpu.block_id x
    %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    %1 = xegpu.load_nd %0[%block_id_x, 0] {layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}  : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
    %2 = vector.multi_reduction <maximumf>, %1, %cst_0 [1] : vector<256x128xf32> to vector<256xf32>
    %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
    %4 = vector.broadcast %3 : vector<256x1xf32>to vector<256x128xf32>
    %9 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    xegpu.store_nd %4, %9[%block_id_x, 0] <{layout =#xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}>: vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    gpu.return
  }

  gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
    //
    //
    // Local reductions
    //
    // Shape cast for SLM store
    //
    // SLM allocation and mem_desc
    //
    // Store to SLM
    //
    // Load from SLM
    //
    // Final reduction

    %offset = arith.constant dense<0> : vector<8x256xindex>
    %acc = arith.constant dense<0.000000e+00> : vector<8xf32>
    %mask = arith.constant dense<true> : vector<8x256xi1>
    %val = xegpu.load %arg0[%offset], %mask <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
    %reduce = vector.multi_reduction <add>, %val, %acc [1] : vector<8x256xf32> to vector<8xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>
      }> : vector<8xf32>
    gpu.return
  }

  gpu.func @splat_constant() {
    %cst_2 = arith.constant dense<0> : vector<8xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>,
        target_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>
      }> : vector<8xindex>
    gpu.return
  }

  gpu.func @step_broadcast() {
    %2 = vector.step : vector<8xindex>
    %bcast = vector.broadcast %2 : vector<8xindex> to vector<256x8xindex>
    %anchor = xegpu.convert_layout %bcast
      <{
        input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>,
        target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>
      }> : vector<256x8xindex>
    gpu.return
  }

  gpu.func @create_nd_tdesc_with_shared_data(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
    gpu.return
  }

  gpu.func @broadcast(%src: memref<128x1xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<128x1xf32>
      -> !xegpu.tensor_desc<128x1xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout =  #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<128x1xf32>
      -> vector<128x1xf32>
    %broadcast = vector.broadcast %load
      : vector<128x1xf32> to vector<128x64xf32>
    %anchor = xegpu.convert_layout %broadcast
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>
      }> : vector<128x64xf32>
    gpu.return
  }

  gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %c0 = arith.constant 0 : index
    %c256 = arith.constant 256 : index
    %c1024 = arith.constant 1024 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    scf.for %arg2 = %c0 to %c1024 step %c256 {
      %3 = xegpu.load_nd %0[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      xegpu.store_nd %3, %1[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    }
    gpu.return
  }

  gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1_i32 = arith.constant 1 : i32
    %c10_i32 = arith.constant 10 : i32
    %c0_i32 = arith.constant 0 : i32
    %c256 = arith.constant 256 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.load_nd %0[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
      %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
      scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
    } do {
    ^bb0(%arg2: vector<256xf32>, %arg3: i32):
      xegpu.store_nd %arg2, %2[0] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      %4 = arith.addi %arg3, %c1_i32 : i32
      %6 = xegpu.load_nd %0[%c256] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %6, %4 : vector<256xf32>, i32
    }
    xegpu.store_nd %3#0, %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %0 = gpu.subgroup_id : index
    %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3 = arith.cmpi eq, %0, %c10 : index
    %4 = scf.if %3 -> (vector<256xf32>) {
      %5 = xegpu.load_nd %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    } else {
      %5 = xegpu.load_nd %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    }
    xegpu.store_nd %4, %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %id = gpu.subgroup_id : index

    %t = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    %d = xegpu.load_nd %t[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}: !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>

    %0 = arith.cmpi eq, %id, %c10 : index
    %1 = scf.if %0 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
      %2 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %2 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    } else {
      %3 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %3 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    }
    xegpu.store_nd %d, %1[0] : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    gpu.return
  }

  gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
    %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
    %1 = xegpu.load_nd %0[0, 0] {layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>} : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
    %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>,
                                   target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
    gpu.return
  }

}
"#,
            custom: r#"module {
  gpu.module @test_distribution {
    gpu.func @create_nd_tdesc(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
    }
    gpu.func @load_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      gpu.return
    }
    gpu.func @store_nd_with_offset(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      xegpu.store_nd %1, %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @prefetch_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      xegpu.prefetch_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @dpas(%arg0: memref<256x128xf16>, %arg1: memref<128x256xf16>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf16> -> !xegpu.tensor_desc<256x128xf16>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf16> -> vector<256x128xf16>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<128x256xf16> -> !xegpu.tensor_desc<128x256xf16>
      %3 = xegpu.load_nd %2[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : !xegpu.tensor_desc<128x256xf16> -> vector<128x256xf16>
      %4 = xegpu.dpas %1, %3 {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>} : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
      gpu.return
    }
    gpu.func @vector_reduce_dim_1(%arg0: memref<256x64xf32>) {
      %cst = arith.constant dense<1.000000e+00> : vector<256xf32>
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x64xf32> -> !xegpu.tensor_desc<256x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : !xegpu.tensor_desc<256x64xf32> -> vector<256x64xf32>
      %2 = vector.multi_reduction <add>, %1, %cst [1] : vector<256x64xf32> to vector<256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : vector<256xf32>
      gpu.return
    }
    gpu.func @non_splat_constant() {
      %cst = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : vector<32x1xindex>
      gpu.return
    }
    gpu.func @vector_transpose(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      %2 = vector.transpose %1, [1, 0] : vector<256x128xf32> to vector<128x256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<128x256xf32>
      gpu.return
    }
    gpu.func @vector_mask_2D() {
      %0 = vector.constant_mask [16, 16] : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @vector_create_mask_2D() {
      %c16 = arith.constant 16 : index
      %0 = vector.create_mask %c16, %c16 : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
      %cst = arith.constant dense<0xFF800000> : vector<256xf32>
      %block_id_x = gpu.block_id x
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %1 = xegpu.load_nd %0[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
      %2 = vector.multi_reduction <maximumf>, %1, %cst [1] : vector<256x128xf32> to vector<256xf32>
      %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
      %4 = vector.broadcast %3 : vector<256x1xf32> to vector<256x128xf32>
      %5 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      xegpu.store_nd %4, %5[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      gpu.return
    }
    gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
      %cst = arith.constant dense<0> : vector<8x256xindex>
      %cst_0 = arith.constant dense<0.000000e+00> : vector<8xf32>
      %cst_1 = arith.constant dense<true> : vector<8x256xi1>
      %0 = xegpu.load %arg0[%cst], %cst_1 <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
      %1 = vector.multi_reduction <add>, %0, %cst_0 [1] : vector<8x256xf32> to vector<8xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : vector<8xf32>
      gpu.return
    }
    gpu.func @splat_constant() {
      %cst = arith.constant dense<0> : vector<8xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : vector<8xindex>
      gpu.return
    }
    gpu.func @step_broadcast() {
      %0 = vector.step : vector<8xindex>
      %1 = vector.broadcast %0 : vector<8xindex> to vector<256x8xindex>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : vector<256x8xindex>
      gpu.return
    }
    gpu.func @create_nd_tdesc_with_shared_data(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      gpu.return
    }
    gpu.func @broadcast(%arg0: memref<128x1xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<128x1xf32> -> !xegpu.tensor_desc<128x1xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : !xegpu.tensor_desc<128x1xf32> -> vector<128x1xf32>
      %2 = vector.broadcast %1 : vector<128x1xf32> to vector<128x64xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : vector<128x64xf32>
      gpu.return
    }
    gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1 = arith.constant 1 : index
      %c10 = arith.constant 10 : index
      %c0 = arith.constant 0 : index
      %c256 = arith.constant 256 : index
      %c1024 = arith.constant 1024 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      scf.for %arg2 = %c0 to %c1024 step %c256 {
        %2 = xegpu.load_nd %0[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        xegpu.store_nd %2, %1[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      }
      gpu.return
    }
    gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1_i32 = arith.constant 1 : i32
      %c10_i32 = arith.constant 10 : i32
      %c0_i32 = arith.constant 0 : i32
      %c256 = arith.constant 256 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.load_nd %0[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
        %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
        scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
      } do {
      ^bb0(%arg2: vector<256xf32>, %arg3: i32):
        xegpu.store_nd %arg2, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
        %4 = arith.addi %arg3, %c1_i32 : i32
        %5 = xegpu.load_nd %0[%c256] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5, %4 : vector<256xf32>, i32
      }
      xegpu.store_nd %3#0, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (vector<256xf32>) {
        %5 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      } else {
        %5 = xegpu.load_nd %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      }
      xegpu.store_nd %4, %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %2 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
        %5 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      } else {
        %5 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      }
      xegpu.store_nd %2, %4[0]  : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      gpu.return
    }
    gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_distribution"}> ({
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg26: memref<256x128xf32>):
      %88 = "xegpu.create_nd_tdesc"(%arg26) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg25: memref<256x128xf32>):
      %86 = "xegpu.create_nd_tdesc"(%arg25) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %87 = "xegpu.load_nd"(%86) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "load_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg24: memref<256x128xf32>):
      %84 = "xegpu.create_nd_tdesc"(%arg24) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %85 = "xegpu.load_nd"(%84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "xegpu.store_nd"(%85, %84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_nd_with_offset"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg23: memref<256x128xf32>):
      %83 = "xegpu.create_nd_tdesc"(%arg23) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      "xegpu.prefetch_nd"(%83) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf16>, memref<128x256xf16>) -> ()}> ({
    ^bb0(%arg21: memref<256x128xf16>, %arg22: memref<128x256xf16>):
      %78 = "xegpu.create_nd_tdesc"(%arg21) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf16>) -> !xegpu.tensor_desc<256x128xf16>
      %79 = "xegpu.load_nd"(%78) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf16>) -> vector<256x128xf16>
      %80 = "xegpu.create_nd_tdesc"(%arg22) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x256xf16>) -> !xegpu.tensor_desc<128x256xf16>
      %81 = "xegpu.load_nd"(%80) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : (!xegpu.tensor_desc<128x256xf16>) -> vector<128x256xf16>
      %82 = "xegpu.dpas"(%79, %81) <{layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf16>, vector<128x256xf16>) -> vector<256x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x64xf32>) -> ()}> ({
    ^bb0(%arg20: memref<256x64xf32>):
      %73 = "arith.constant"() <{value = dense<1.000000e+00> : vector<256xf32>}> : () -> vector<256xf32>
      %74 = "xegpu.create_nd_tdesc"(%arg20) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x64xf32>) -> !xegpu.tensor_desc<256x64xf32>
      %75 = "xegpu.load_nd"(%74) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : (!xegpu.tensor_desc<256x64xf32>) -> vector<256x64xf32>
      %76 = "vector.multi_reduction"(%75, %73) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<256x64xf32>, vector<256xf32>) -> vector<256xf32>
      %77 = "xegpu.convert_layout"(%76) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : (vector<256xf32>) -> vector<256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_reduce_dim_1"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %71 = "arith.constant"() <{value = dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>}> : () -> vector<32x1xindex>
      %72 = "xegpu.convert_layout"(%71) <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : (vector<32x1xindex>) -> vector<32x1xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "non_splat_constant"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg19: memref<256x128xf32>):
      %67 = "xegpu.create_nd_tdesc"(%arg19) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %68 = "xegpu.load_nd"(%67) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      %69 = "vector.transpose"(%68) <{permutation = array<i64: 1, 0>}> : (vector<256x128xf32>) -> vector<128x256xf32>
      %70 = "xegpu.convert_layout"(%69) <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<128x256xf32>) -> vector<128x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_transpose"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %65 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16, 16>}> : () -> vector<256x128xi1>
      %66 = "xegpu.convert_layout"(%65) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %62 = "arith.constant"() <{value = 16 : index}> : () -> index
      %63 = "vector.create_mask"(%62, %62) : (index, index) -> vector<256x128xi1>
      %64 = "xegpu.convert_layout"(%63) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_create_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = (memref<4096x128xf32>, memref<4096x128xf32>) -> ()}> ({
    ^bb0(%arg17: memref<4096x128xf32>, %arg18: memref<4096x128xf32>):
      %54 = "arith.constant"() <{value = dense<0xFF800000> : vector<256xf32>}> : () -> vector<256xf32>
      %55 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %56 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %57 = "xegpu.load_nd"(%56, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> vector<256x128xf32>
      %58 = "vector.multi_reduction"(%57, %54) <{kind = #vector.kind<maximumf>, reduction_dims = array<i64: 1>}> : (vector<256x128xf32>, vector<256xf32>) -> vector<256xf32>
      %59 = "vector.shape_cast"(%58) : (vector<256xf32>) -> vector<256x1xf32>
      %60 = "vector.broadcast"(%59) : (vector<256x1xf32>) -> vector<256x128xf32>
      %61 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      "xegpu.store_nd"(%60, %61, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "distribute_shapecast_expandunitdims_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<2048xf32, 1>) -> (), kernel}> ({
    ^bb0(%arg16: memref<2048xf32, 1>):
      %48 = "arith.constant"() <{value = dense<0> : vector<8x256xindex>}> : () -> vector<8x256xindex>
      %49 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8xf32>}> : () -> vector<8xf32>
      %50 = "arith.constant"() <{value = dense<true> : vector<8x256xi1>}> : () -> vector<8x256xi1>
      %51 = "xegpu.load"(%arg16, %48, %50) <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : (memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1>) -> vector<8x256xf32>
      %52 = "vector.multi_reduction"(%51, %49) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<8x256xf32>, vector<8xf32>) -> vector<8xf32>
      %53 = "xegpu.convert_layout"(%52) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : (vector<8xf32>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "reduction_cross_sg_rr"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %46 = "arith.constant"() <{value = dense<0> : vector<8xindex>}> : () -> vector<8xindex>
      %47 = "xegpu.convert_layout"(%46) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : (vector<8xindex>) -> vector<8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "splat_constant"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %43 = "vector.step"() : () -> vector<8xindex>
      %44 = "vector.broadcast"(%43) : (vector<8xindex>) -> vector<256x8xindex>
      %45 = "xegpu.convert_layout"(%44) <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : (vector<256x8xindex>) -> vector<256x8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "step_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg15: memref<256x128xf32>):
      %42 = "xegpu.create_nd_tdesc"(%arg15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc_with_shared_data"} : () -> ()
    "gpu.func"() <{function_type = (memref<128x1xf32>) -> ()}> ({
    ^bb0(%arg14: memref<128x1xf32>):
      %38 = "xegpu.create_nd_tdesc"(%arg14) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x1xf32>) -> !xegpu.tensor_desc<128x1xf32>
      %39 = "xegpu.load_nd"(%38) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<128x1xf32>) -> vector<128x1xf32>
      %40 = "vector.broadcast"(%39) : (vector<128x1xf32>) -> vector<128x64xf32>
      %41 = "xegpu.convert_layout"(%40) <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : (vector<128x64xf32>) -> vector<128x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg11: memref<1024xf32>, %arg12: memref<1024xf32>):
      %30 = "arith.constant"() <{value = 1 : index}> : () -> index
      %31 = "arith.constant"() <{value = 10 : index}> : () -> index
      %32 = "arith.constant"() <{value = 0 : index}> : () -> index
      %33 = "arith.constant"() <{value = 256 : index}> : () -> index
      %34 = "arith.constant"() <{value = 1024 : index}> : () -> index
      %35 = "xegpu.create_nd_tdesc"(%arg11) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %36 = "xegpu.create_nd_tdesc"(%arg12) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      "scf.for"(%32, %34, %33) ({
      ^bb0(%arg13: index):
        %37 = "xegpu.load_nd"(%35, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "xegpu.store_nd"(%37, %36, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_for"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg5: memref<1024xf32>, %arg6: memref<1024xf32>):
      %19 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %20 = "arith.constant"() <{value = 10 : i32}> : () -> i32
      %21 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %22 = "arith.constant"() <{value = 256 : index}> : () -> index
      %23 = "xegpu.create_nd_tdesc"(%arg5) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %24 = "xegpu.load_nd"(%23) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
      %25 = "xegpu.create_nd_tdesc"(%arg6) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %26:2 = "scf.while"(%24, %21) ({
      ^bb0(%arg9: vector<256xf32>, %arg10: i32):
        %29 = "arith.cmpi"(%arg10, %20) <{predicate = 2 : i64}> : (i32, i32) -> i1
        "scf.condition"(%29, %arg9, %arg10) : (i1, vector<256xf32>, i32) -> ()
      }, {
      ^bb0(%arg7: vector<256xf32>, %arg8: i32):
        "xegpu.store_nd"(%arg7, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
        %27 = "arith.addi"(%arg8, %19) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %28 = "xegpu.load_nd"(%23, %22) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "scf.yield"(%28, %27) : (vector<256xf32>, i32) -> ()
      }) : (vector<256xf32>, i32) -> (vector<256xf32>, i32)
      "xegpu.store_nd"(%26#0, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_while_and_condition"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg3: memref<1024xf32>, %arg4: memref<1024xf32>):
      %11 = "arith.constant"() <{value = 10 : index}> : () -> index
      %12 = "gpu.subgroup_id"() : () -> index
      %13 = "xegpu.create_nd_tdesc"(%arg3) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %14 = "xegpu.create_nd_tdesc"(%arg4) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %15 = "arith.cmpi"(%12, %11) <{predicate = 0 : i64}> : (index, index) -> i1
      %16 = "scf.if"(%15) ({
        %18 = "xegpu.load_nd"(%13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%18) : (vector<256xf32>) -> ()
      }, {
        %17 = "xegpu.load_nd"(%14) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%17) : (vector<256xf32>) -> ()
      }) : (i1) -> vector<256xf32>
      "xegpu.store_nd"(%16, %13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg1: memref<1024xf32>, %arg2: memref<1024xf32>):
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "gpu.subgroup_id"() : () -> index
      %5 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %6 = "xegpu.load_nd"(%5) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> vector<256xf32>
      %7 = "arith.cmpi"(%4, %3) <{predicate = 0 : i64}> : (index, index) -> i1
      %8 = "scf.if"(%7) ({
        %10 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%10) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }, {
        %9 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%9) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }) : (i1) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      "xegpu.store_nd"(%6, %8) <{const_offsets = array<i64: 0>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if_tensor_desc"} : () -> ()
    "gpu.func"() <{function_type = (memref<32x64xf32>) -> ()}> ({
    ^bb0(%arg0: memref<32x64xf32>):
      %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<32x64xf32>) -> !xegpu.tensor_desc<32x64xf32>
      %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : (!xegpu.tensor_desc<32x64xf32>) -> vector<32x64xf32>
      %2 = "xegpu.convert_layout"(%1) <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : (vector<32x64xf32>) -> vector<32x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "convert_layout_optimal"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_1 {
            input: r#"#a = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>
#b = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>
#c = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>
#a_prefetch = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>
#b_prefetch = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>
module @gemm attributes {gpu.container_module} {
  func.func @test(%A: memref<256x256xf16>, %B: memref<256x256xf16>, %C: memref<256x256xf32>) -> memref<256x256xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c32 = arith.constant 32 : index
    %c64 = arith.constant 64 : index
    %c128 = arith.constant 128 : index
    %c512 = arith.constant 512 : index
    %A_gpu = gpu.alloc () : memref<256x256xf16>
    gpu.memcpy %A_gpu, %A : memref<256x256xf16>, memref<256x256xf16>
    %B_gpu = gpu.alloc () : memref<256x256xf16>
    gpu.memcpy %B_gpu, %B : memref<256x256xf16>, memref<256x256xf16>
    %C_gpu = gpu.alloc () : memref<256x256xf32>
    gpu.memcpy %C_gpu, %C : memref<256x256xf32>, memref<256x256xf32>
    // NOTE: Here we can't use [8, 64] wi threads following
    // the SG thread layout of [8, 4]. Because runtime will linearize
    // the x dimension first (we need y dimension to be linearized first).
    // So just use linearized thread layout of [512, 1] wi threads.
    gpu.launch_func  @test_kernel::@test_kernel blocks in (%c1, %c1, %c1) threads in (%c512, %c1, %c1) args(%A_gpu : memref<256x256xf16>, %B_gpu : memref<256x256xf16>, %C_gpu : memref<256x256xf32>)
    gpu.wait // Wait for the kernel to finish.
    gpu.memcpy %C, %C_gpu : memref<256x256xf32>, memref<256x256xf32>
    gpu.dealloc %A_gpu : memref<256x256xf16>
    gpu.dealloc %B_gpu : memref<256x256xf16>
    gpu.dealloc %C_gpu : memref<256x256xf32>
    return %C : memref<256x256xf32>
  }

  gpu.module @test_kernel   {
    gpu.func @test_kernel(%A: memref<256x256xf16>, %B: memref<256x256xf16>, %C: memref<256x256xf32>) kernel  {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c32 = arith.constant 32 : index
      %c64 = arith.constant 64 : index
      %c96 = arith.constant 96 : index
      %c256 = arith.constant 256 : index
      %c4096 = arith.constant 4096 : index
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %m = arith.muli %block_id_x, %c256 : index
      %n = arith.muli %block_id_y, %c256 : index
      %c_tdesc = xegpu.create_nd_tdesc %C : memref<256x256xf32> -> !xegpu.tensor_desc<256x256xf32, #c>
      %c_init_value = xegpu.load_nd %c_tdesc[%m, %n] {layout = #c}: !xegpu.tensor_desc<256x256xf32, #c> -> vector<256x256xf32>
      %a_tdesc = xegpu.create_nd_tdesc %A : memref<256x256xf16> -> !xegpu.tensor_desc<256x32xf16, #a>
      %b_tdesc = xegpu.create_nd_tdesc %B : memref<256x256xf16> -> !xegpu.tensor_desc<32x256xf16, #b>
      // Prefetch A 3 times.
      %a_prefetch_tdesc = xegpu.create_nd_tdesc %A : memref<256x256xf16> -> !xegpu.tensor_desc<256x32xf16, #a_prefetch>
      xegpu.prefetch_nd %a_prefetch_tdesc[%m, %c0] {layout = #a_prefetch}: !xegpu.tensor_desc<256x32xf16, #a_prefetch>
      xegpu.prefetch_nd %a_prefetch_tdesc[%m, %c32] {layout = #a_prefetch}: !xegpu.tensor_desc<256x32xf16, #a_prefetch>
      xegpu.prefetch_nd %a_prefetch_tdesc[%m, %c64] {layout = #a_prefetch}: !xegpu.tensor_desc<256x32xf16, #a_prefetch>
       // Prefetch B 3 times.
      %b_prefetch_tdesc = xegpu.create_nd_tdesc %B : memref<256x256xf16> -> !xegpu.tensor_desc<32x256xf16, #b_prefetch>
      xegpu.prefetch_nd %b_prefetch_tdesc[%c0, %n] {layout = #b_prefetch}: !xegpu.tensor_desc<32x256xf16, #b_prefetch>
      xegpu.prefetch_nd %b_prefetch_tdesc[%c32, %n] {layout = #b_prefetch}: !xegpu.tensor_desc<32x256xf16, #b_prefetch>
      xegpu.prefetch_nd %b_prefetch_tdesc[%c64, %n] {layout = #b_prefetch}: !xegpu.tensor_desc<32x256xf16, #b_prefetch>

      %out = scf.for %k = %c0 to %c256 step %c32
        iter_args(%c_value = %c_init_value)
        -> (vector<256x256xf32>) {
        %a_value = xegpu.load_nd %a_tdesc[%m, %k]  {layout = #a}: !xegpu.tensor_desc<256x32xf16, #a> -> vector<256x32xf16>
        %b_value = xegpu.load_nd %b_tdesc[%k, %n] {layout = #b}: !xegpu.tensor_desc<32x256xf16, #b> -> vector<32x256xf16>
        // Prefetch next tiles.
        %prefetch_offset = arith.addi %k, %c96 : index
        xegpu.prefetch_nd %a_prefetch_tdesc[%m, %prefetch_offset] {layout = #a_prefetch}: !xegpu.tensor_desc<256x32xf16, #a_prefetch>
        xegpu.prefetch_nd %b_prefetch_tdesc[%prefetch_offset, %n] {layout = #b_prefetch}: !xegpu.tensor_desc<32x256xf16, #b_prefetch>
        %c_new_value = xegpu.dpas %a_value, %b_value, %c_value {layout_a = #a, layout_b = #b, layout_cd = #c}
          : vector<256x32xf16>, vector<32x256xf16>, vector<256x256xf32> -> vector<256x256xf32>
        scf.yield %c_new_value : vector<256x256xf32>
      }
      xegpu.store_nd %out, %c_tdesc[%m, %n] {layout = #c}: vector<256x256xf32>, !xegpu.tensor_desc<256x256xf32, #c>
      gpu.return
    }
  }

  func.func @main() attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c1_f16 = arith.constant 1.0 : f16
    %c2_f16 = arith.constant 2.0 : f16
    %c256 = arith.constant 256 : index
    %cf_0 = arith.constant 0.0 : f16
    %cf_1 = arith.constant 1.0 : f16
    %A = memref.alloc() : memref<256x256xf16>
    %B = memref.alloc() : memref<256x256xf16>
    %C = memref.alloc() : memref<256x256xf32>
    %C_ref = memref.alloc() : memref<256x256xf32>
    %c_gen_int = arith.constant 0 : i1
    %cf_lower = arith.constant -0.5 : f32
    %cf_upper = arith.constant 0.5 : f32
    // Intialize matrix A ; A[i, j] = j
    scf.for %i = %c0 to %c256 step %c1 {
      scf.for %j = %c0 to %c256 step %c1 {
        %t = index.castu %j : index to i16
        %val = arith.uitofp %t : i16 to f16
        memref.store %val, %A[%i, %j] : memref<256x256xf16>
      }
    }

    // Initialize the B matrix
    // Make matrix B an identity matrix
    scf.for %i = %c0 to %c256 step %c1 {
      scf.for %j = %c0 to %c256 step %c1 {
        %i_i32 = index.castu %i : index to i32
        %j_i32 = index.castu %j : index to i32
        %i_j_same = arith.cmpi eq, %i_i32, %j_i32 : i32

        scf.if %i_j_same {
          memref.store %cf_1, %B[%i, %j] : memref<256x256xf16>
        } else {
          memref.store %cf_0, %B[%i, %j] : memref<256x256xf16>
        }
      }
    }

    // Initialize matrix C and C_ref ; C[i, j] = 0
    %c0_f32 = arith.constant 0.0 : f32
    scf.for %i = %c0 to %c256 step %c1 {
      scf.for %j = %c0 to %c256 step %c1 {
        memref.store %c0_f32, %C[%i, %j] : memref<256x256xf32>
        memref.store %c0_f32, %C_ref[%i, %j] : memref<256x256xf32>
      }
    }

    // Run GPU version.
    %2 = call @test(%A, %B, %C) : (memref<256x256xf16>, memref<256x256xf16>, memref<256x256xf32>) -> memref<256x256xf32>
    %gpu_result_cast = memref.cast %2 : memref<256x256xf32> to memref<*xf32>
    call @printMemrefF32(%gpu_result_cast) : (memref<*xf32>) -> ()

    memref.dealloc %A : memref<256x256xf16>
    memref.dealloc %B : memref<256x256xf16>
    memref.dealloc %C : memref<256x256xf32>
    memref.dealloc %C_ref : memref<256x256xf32>
    return
  }
  func.func private @printMemrefF32(memref<*xf32>) attributes {llvm.emit_c_interface}
}
"#,
            custom: r#"module @gemm attributes {gpu.container_module} {
  func.func @test(%arg0: memref<256x256xf16>, %arg1: memref<256x256xf16>, %arg2: memref<256x256xf32>) -> memref<256x256xf32> attributes {llvm.emit_c_interface} {
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c8 = arith.constant 8 : index
    %c16 = arith.constant 16 : index
    %c32 = arith.constant 32 : index
    %c64 = arith.constant 64 : index
    %c128 = arith.constant 128 : index
    %c512 = arith.constant 512 : index
    %memref = gpu.alloc  () : memref<256x256xf16>
    gpu.memcpy  %memref, %arg0 : memref<256x256xf16>, memref<256x256xf16>
    %memref_0 = gpu.alloc  () : memref<256x256xf16>
    gpu.memcpy  %memref_0, %arg1 : memref<256x256xf16>, memref<256x256xf16>
    %memref_1 = gpu.alloc  () : memref<256x256xf32>
    gpu.memcpy  %memref_1, %arg2 : memref<256x256xf32>, memref<256x256xf32>
    gpu.launch_func  @test_kernel::@test_kernel blocks in (%c1, %c1, %c1) threads in (%c512, %c1, %c1)  args(%memref : memref<256x256xf16>, %memref_0 : memref<256x256xf16>, %memref_1 : memref<256x256xf32>)
    gpu.wait 
    gpu.memcpy  %arg2, %memref_1 : memref<256x256xf32>, memref<256x256xf32>
    gpu.dealloc  %memref : memref<256x256xf16>
    gpu.dealloc  %memref_0 : memref<256x256xf16>
    gpu.dealloc  %memref_1 : memref<256x256xf32>
    return %arg2 : memref<256x256xf32>
  }
  gpu.module @test_kernel {
    gpu.func @test_kernel(%arg0: memref<256x256xf16>, %arg1: memref<256x256xf16>, %arg2: memref<256x256xf32>) kernel {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c32 = arith.constant 32 : index
      %c64 = arith.constant 64 : index
      %c96 = arith.constant 96 : index
      %c256 = arith.constant 256 : index
      %c4096 = arith.constant 4096 : index
      %block_id_x = gpu.block_id x
      %block_id_y = gpu.block_id y
      %0 = arith.muli %block_id_x, %c256 : index
      %1 = arith.muli %block_id_y, %c256 : index
      %2 = xegpu.create_nd_tdesc %arg2 : memref<256x256xf32> -> !xegpu.tensor_desc<256x256xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>>
      %3 = xegpu.load_nd %2[%0, %1] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x256xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>> -> vector<256x256xf32>
      %4 = xegpu.create_nd_tdesc %arg0 : memref<256x256xf16> -> !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>>
      %5 = xegpu.create_nd_tdesc %arg1 : memref<256x256xf16> -> !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>>
      %6 = xegpu.create_nd_tdesc %arg0 : memref<256x256xf16> -> !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>
      xegpu.prefetch_nd %6[%0, %c0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>
      xegpu.prefetch_nd %6[%0, %c32] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>
      xegpu.prefetch_nd %6[%0, %c64] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>
      %7 = xegpu.create_nd_tdesc %arg1 : memref<256x256xf16> -> !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>
      xegpu.prefetch_nd %7[%c0, %1] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>
      xegpu.prefetch_nd %7[%c32, %1] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>
      xegpu.prefetch_nd %7[%c64, %1] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>
      %8 = scf.for %arg3 = %c0 to %c256 step %c32 iter_args(%arg4 = %3) -> (vector<256x256xf32>) {
        %9 = xegpu.load_nd %4[%0, %arg3] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>> -> vector<256x32xf16>
        %10 = xegpu.load_nd %5[%arg3, %1] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>}> : !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>> -> vector<32x256xf16>
        %11 = arith.addi %arg3, %c96 : index
        xegpu.prefetch_nd %6[%0, %11] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>
        xegpu.prefetch_nd %7[%11, %1] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>
        %12 = xegpu.dpas %9, %10, %arg4 {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>, layout_b = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>, layout_cd = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>} : vector<256x32xf16>, vector<32x256xf16>, vector<256x256xf32> -> vector<256x256xf32>
        scf.yield %12 : vector<256x256xf32>
      }
      xegpu.store_nd %8, %2[%0, %1] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>}> : vector<256x256xf32>, !xegpu.tensor_desc<256x256xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>>
      gpu.return
    }
  }
  func.func @main() attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cst = arith.constant 1.000000e+00 : f16
    %cst_0 = arith.constant 2.000000e+00 : f16
    %c256 = arith.constant 256 : index
    %cst_1 = arith.constant 0.000000e+00 : f16
    %cst_2 = arith.constant 1.000000e+00 : f16
    %alloc = memref.alloc() : memref<256x256xf16>
    %alloc_3 = memref.alloc() : memref<256x256xf16>
    %alloc_4 = memref.alloc() : memref<256x256xf32>
    %alloc_5 = memref.alloc() : memref<256x256xf32>
    %false = arith.constant false
    %cst_6 = arith.constant -5.000000e-01 : f32
    %cst_7 = arith.constant 5.000000e-01 : f32
    scf.for %arg0 = %c0 to %c256 step %c1 {
      scf.for %arg1 = %c0 to %c256 step %c1 {
        %1 = index.castu %arg1 : index to i16
        %2 = arith.uitofp %1 : i16 to f16
        memref.store %2, %alloc[%arg0, %arg1] : memref<256x256xf16>
      }
    }
    scf.for %arg0 = %c0 to %c256 step %c1 {
      scf.for %arg1 = %c0 to %c256 step %c1 {
        %1 = index.castu %arg0 : index to i32
        %2 = index.castu %arg1 : index to i32
        %3 = arith.cmpi eq, %1, %2 : i32
        scf.if %3 {
          memref.store %cst_2, %alloc_3[%arg0, %arg1] : memref<256x256xf16>
        } else {
          memref.store %cst_1, %alloc_3[%arg0, %arg1] : memref<256x256xf16>
        }
      }
    }
    %cst_8 = arith.constant 0.000000e+00 : f32
    scf.for %arg0 = %c0 to %c256 step %c1 {
      scf.for %arg1 = %c0 to %c256 step %c1 {
        memref.store %cst_8, %alloc_4[%arg0, %arg1] : memref<256x256xf32>
        memref.store %cst_8, %alloc_5[%arg0, %arg1] : memref<256x256xf32>
      }
    }
    %0 = call @test(%alloc, %alloc_3, %alloc_4) : (memref<256x256xf16>, memref<256x256xf16>, memref<256x256xf32>) -> memref<256x256xf32>
    %cast = memref.cast %0 : memref<256x256xf32> to memref<*xf32>
    call @printMemrefF32(%cast) : (memref<*xf32>) -> ()
    memref.dealloc %alloc : memref<256x256xf16>
    memref.dealloc %alloc_3 : memref<256x256xf16>
    memref.dealloc %alloc_4 : memref<256x256xf32>
    memref.dealloc %alloc_5 : memref<256x256xf32>
    return
  }
  func.func private @printMemrefF32(memref<*xf32>) attributes {llvm.emit_c_interface}
}

"#,
            generic: r#""builtin.module"() <{sym_name = "gemm"}> ({
  "func.func"() <{function_type = (memref<256x256xf16>, memref<256x256xf16>, memref<256x256xf32>) -> memref<256x256xf32>, sym_name = "test"}> ({
  ^bb0(%arg11: memref<256x256xf16>, %arg12: memref<256x256xf16>, %arg13: memref<256x256xf32>):
    %44 = "arith.constant"() <{value = 1 : index}> : () -> index
    %45 = "arith.constant"() <{value = 4 : index}> : () -> index
    %46 = "arith.constant"() <{value = 8 : index}> : () -> index
    %47 = "arith.constant"() <{value = 16 : index}> : () -> index
    %48 = "arith.constant"() <{value = 32 : index}> : () -> index
    %49 = "arith.constant"() <{value = 64 : index}> : () -> index
    %50 = "arith.constant"() <{value = 128 : index}> : () -> index
    %51 = "arith.constant"() <{value = 512 : index}> : () -> index
    %52 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<256x256xf16>
    "gpu.memcpy"(%52, %arg11) : (memref<256x256xf16>, memref<256x256xf16>) -> ()
    %53 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<256x256xf16>
    "gpu.memcpy"(%53, %arg12) : (memref<256x256xf16>, memref<256x256xf16>) -> ()
    %54 = "gpu.alloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> memref<256x256xf32>
    "gpu.memcpy"(%54, %arg13) : (memref<256x256xf32>, memref<256x256xf32>) -> ()
    "gpu.launch_func"(%44, %44, %44, %51, %44, %44, %52, %53, %54) <{kernel = @test_kernel::@test_kernel, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 3, 0>}> : (index, index, index, index, index, index, memref<256x256xf16>, memref<256x256xf16>, memref<256x256xf32>) -> ()
    "gpu.wait"() : () -> ()
    "gpu.memcpy"(%arg13, %54) : (memref<256x256xf32>, memref<256x256xf32>) -> ()
    "gpu.dealloc"(%52) : (memref<256x256xf16>) -> ()
    "gpu.dealloc"(%53) : (memref<256x256xf16>) -> ()
    "gpu.dealloc"(%54) : (memref<256x256xf32>) -> ()
    "func.return"(%arg13) : (memref<256x256xf32>) -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "gpu.module"() <{sym_name = "test_kernel"}> ({
    "gpu.func"() <{function_type = (memref<256x256xf16>, memref<256x256xf16>, memref<256x256xf32>) -> (), kernel}> ({
    ^bb0(%arg6: memref<256x256xf16>, %arg7: memref<256x256xf16>, %arg8: memref<256x256xf32>):
      %22 = "arith.constant"() <{value = 0 : index}> : () -> index
      %23 = "arith.constant"() <{value = 1 : index}> : () -> index
      %24 = "arith.constant"() <{value = 32 : index}> : () -> index
      %25 = "arith.constant"() <{value = 64 : index}> : () -> index
      %26 = "arith.constant"() <{value = 96 : index}> : () -> index
      %27 = "arith.constant"() <{value = 256 : index}> : () -> index
      %28 = "arith.constant"() <{value = 4096 : index}> : () -> index
      %29 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %30 = "gpu.block_id"() <{dimension = #gpu<dim y>}> : () -> index
      %31 = "arith.muli"(%29, %27) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %32 = "arith.muli"(%30, %27) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %33 = "xegpu.create_nd_tdesc"(%arg8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x256xf32>) -> !xegpu.tensor_desc<256x256xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>>
      %34 = "xegpu.load_nd"(%33, %31, %32) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x256xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>>, index, index) -> vector<256x256xf32>
      %35 = "xegpu.create_nd_tdesc"(%arg6) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x256xf16>) -> !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>>
      %36 = "xegpu.create_nd_tdesc"(%arg7) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x256xf16>) -> !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>>
      %37 = "xegpu.create_nd_tdesc"(%arg6) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x256xf16>) -> !xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>
      "xegpu.prefetch_nd"(%37, %31, %22) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
      "xegpu.prefetch_nd"(%37, %31, %24) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
      "xegpu.prefetch_nd"(%37, %31, %25) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
      %38 = "xegpu.create_nd_tdesc"(%arg7) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x256xf16>) -> !xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>
      "xegpu.prefetch_nd"(%38, %22, %32) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
      "xegpu.prefetch_nd"(%38, %24, %32) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
      "xegpu.prefetch_nd"(%38, %25, %32) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
      %39 = "scf.for"(%22, %27, %24, %34) ({
      ^bb0(%arg9: index, %arg10: vector<256x256xf32>):
        %40 = "xegpu.load_nd"(%35, %31, %arg9) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>>, index, index) -> vector<256x32xf16>
        %41 = "xegpu.load_nd"(%36, %arg9, %32) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>}> : (!xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>>, index, index) -> vector<32x256xf16>
        %42 = "arith.addi"(%arg9, %26) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "xegpu.prefetch_nd"(%37, %31, %42) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x32xf16, #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
        "xegpu.prefetch_nd"(%38, %42, %32) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<32x256xf16, #xegpu.layout<sg_layout = [4, 8], sg_data = [8, 32], inst_data = [8, 16]>>, index, index) -> ()
        %43 = "xegpu.dpas"(%40, %41, %arg10) <{layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 32], inst_data = [8, 16]>, layout_b = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [16, 16]>, layout_cd = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>}> : (vector<256x32xf16>, vector<32x256xf16>, vector<256x256xf32>) -> vector<256x256xf32>
        "scf.yield"(%43) : (vector<256x256xf32>) -> ()
      }) : (index, index, index, vector<256x256xf32>) -> vector<256x256xf32>
      "xegpu.store_nd"(%39, %33, %31, %32) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>}> : (vector<256x256xf32>, !xegpu.tensor_desc<256x256xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 64], inst_data = [8, 16]>>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "test_kernel"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
    %3 = "arith.constant"() <{value = 2.000000e+00 : f16}> : () -> f16
    %4 = "arith.constant"() <{value = 256 : index}> : () -> index
    %5 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
    %6 = "arith.constant"() <{value = 1.000000e+00 : f16}> : () -> f16
    %7 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256x256xf16>
    %8 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256x256xf16>
    %9 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256x256xf32>
    %10 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256x256xf32>
    %11 = "arith.constant"() <{value = false}> : () -> i1
    %12 = "arith.constant"() <{value = -5.000000e-01 : f32}> : () -> f32
    %13 = "arith.constant"() <{value = 5.000000e-01 : f32}> : () -> f32
    "scf.for"(%0, %4, %1) ({
    ^bb0(%arg4: index):
      "scf.for"(%0, %4, %1) ({
      ^bb0(%arg5: index):
        %20 = "index.castu"(%arg5) : (index) -> i16
        %21 = "arith.uitofp"(%20) : (i16) -> f16
        "memref.store"(%21, %7, %arg4, %arg5) : (f16, memref<256x256xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "scf.for"(%0, %4, %1) ({
    ^bb0(%arg2: index):
      "scf.for"(%0, %4, %1) ({
      ^bb0(%arg3: index):
        %17 = "index.castu"(%arg2) : (index) -> i32
        %18 = "index.castu"(%arg3) : (index) -> i32
        %19 = "arith.cmpi"(%17, %18) <{predicate = 0 : i64}> : (i32, i32) -> i1
        "scf.if"(%19) ({
          "memref.store"(%6, %8, %arg2, %arg3) : (f16, memref<256x256xf16>, index, index) -> ()
          "scf.yield"() : () -> ()
        }, {
          "memref.store"(%5, %8, %arg2, %arg3) : (f16, memref<256x256xf16>, index, index) -> ()
          "scf.yield"() : () -> ()
        }) : (i1) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %14 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "scf.for"(%0, %4, %1) ({
    ^bb0(%arg0: index):
      "scf.for"(%0, %4, %1) ({
      ^bb0(%arg1: index):
        "memref.store"(%14, %9, %arg0, %arg1) : (f32, memref<256x256xf32>, index, index) -> ()
        "memref.store"(%14, %10, %arg0, %arg1) : (f32, memref<256x256xf32>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %15 = "func.call"(%7, %8, %9) <{callee = @test}> : (memref<256x256xf16>, memref<256x256xf16>, memref<256x256xf32>) -> memref<256x256xf32>
    %16 = "memref.cast"(%15) : (memref<256x256xf32>) -> memref<*xf32>
    "func.call"(%16) <{callee = @printMemrefF32}> : (memref<*xf32>) -> ()
    "memref.dealloc"(%7) : (memref<256x256xf16>) -> ()
    "memref.dealloc"(%8) : (memref<256x256xf16>) -> ()
    "memref.dealloc"(%9) : (memref<256x256xf32>) -> ()
    "memref.dealloc"(%10) : (memref<256x256xf32>) -> ()
    "func.return"() : () -> ()
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
}) {gpu.container_module} : () -> ()

"#,
        }
        accept xegpu_dialect_cover_2 {
            input: r#"gpu.module @test {

  gpu.func @create_nd_tdesc(%src: memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> {
    %tdesc = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    gpu.return %tdesc : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
  }

//-----
  gpu.func @create_nd_tdesc_1d(%src: memref<64xf32>) -> !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>> {
    %tdesc = xegpu.create_nd_tdesc %src : memref<64xf32> -> !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>>
    gpu.return %tdesc : !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>>
  }

//-----
  gpu.func @prefetch_nd_tdesc(%src: memref<24x32xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    xegpu.prefetch_nd %tdesc[0, 0] : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    gpu.return
  }

//-----
  gpu.func @prefetch_nd_tdesc_1d(%src: memref<64xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<64xf32> -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
    xegpu.prefetch_nd %tdesc[0] : !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
    gpu.return
  }

//-----
  gpu.func @load_nd(%src: memref<24x32xf32>) -> vector<24x32xf32> {
    %tdesc = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    %ld = xegpu.load_nd %tdesc[0, 0] : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> -> vector<24x32xf32>
    gpu.return %ld : vector<24x32xf32>
  }

//-----
  gpu.func @load_nd_1d(%src: memref<64xf32>) -> vector<64xf32> {
    %tdesc = xegpu.create_nd_tdesc %src : memref<64xf32> -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
    %data = xegpu.load_nd %tdesc[0] : !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>> -> vector<64xf32>
    gpu.return %data : vector<64xf32>
  }

//-----
  gpu.func @store_nd(%src: memref<24x32xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    %data = arith.constant dense<9.0> : vector<24x32xf32>
    xegpu.store_nd %data, %tdesc[0, 0] : vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    gpu.return
  }

//-----
  gpu.func @store_nd_1d(%src: memref<64xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<64xf32> -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
    %data = arith.constant dense<9.0> : vector<64xf32>
    xegpu.store_nd %data, %tdesc[0] : vector<64xf32>, !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
    gpu.return
  }

//-----
  gpu.func @createNd_loadNd_storeNd(%src: memref<24x32xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    %data = arith.constant dense<9.0> : vector<24x32xf32>
    %ld = xegpu.load_nd %tdesc[0, 0] : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> -> vector<24x32xf32>
    %add = arith.addf %data, %ld : vector<24x32xf32>
    xegpu.store_nd %add, %tdesc[0, 0] : vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    gpu.return
  }

//-----
  gpu.func @dpas(%a: vector<32x32xf16>, %b: vector<32x32xf16>) -> vector<32x32xf32> {
    %c = xegpu.dpas %a, %b : vector<32x32xf16>, vector<32x32xf16> -> vector<32x32xf32>
    gpu.return %c : vector<32x32xf32>
  }

//-----
  gpu.func @load_with_offsets(%src: ui64) -> vector<32xf32> {
      %cst = arith.constant dense<[
      0,   8,  16,  24,  32,  40,  48,  56,
      64,  72,  80,  88,  96, 104, 112, 120,
      128, 136, 144, 152, 160, 168, 176, 184,
      192, 200, 208, 216, 224, 232, 240, 248
      ]> : vector<32xindex>

      %c17 = arith.constant 17: index
      %mask = vector.create_mask %c17: vector<32xi1>
      %ld = xegpu.load %src[%cst], %mask {chunk_size = 1, layout = #xegpu.layout<inst_data = [16]>, l1_hint = #xegpu.cache_hint<cached>} : ui64, vector<32xindex>, vector<32xi1> -> vector<32xf32>

      gpu.return %ld : vector<32xf32>
  }

//-----
  gpu.func @store_with_offsets(%src: ui64) {
      %cst = arith.constant dense<[
      0,   8,  16,  24,  32,  40,  48,  56,
      64,  72,  80,  88,  96, 104, 112, 120,
      128, 136, 144, 152, 160, 168, 176, 184,
      192, 200, 208, 216, 224, 232, 240, 248
      ]> : vector<32xindex>

      %c17 = arith.constant 17: index
      %mask = vector.create_mask %c17: vector<32xi1>

      %st_vec = arith.constant dense<1023.0>: vector<32xf32>
      xegpu.store %st_vec, %src[%cst], %mask {chunk_size = 1, layout = #xegpu.layout<inst_data = [16]>, l1_hint = #xegpu.cache_hint<cached>} : vector<32xf32>, ui64, vector<32xindex>, vector<32xi1>

      gpu.return
  }

//-----
   gpu.func @load_with_offsets_chunk(%src: ui64) -> vector<32x4xf32> {
    %cst = arith.constant dense<[
        0,   8,  16,  24,  32,  40,  48,  56,
        64,  72,  80,  88,  96, 104, 112, 120,
        128, 136, 144, 152, 160, 168, 176, 184,
        192, 200, 208, 216, 224, 232, 240, 248
    ]> : vector<32xindex>

    %c17 = arith.constant 17: index
    %mask = vector.create_mask %c17: vector<32xi1>
    %ld = xegpu.load %src[%cst], %mask {chunk_size = 4, layout = #xegpu.layout<inst_data = [16, 2]>, l1_hint = #xegpu.cache_hint<cached>} : ui64, vector<32xindex>, vector<32xi1> -> vector<32x4xf32>
    gpu.return %ld : vector<32x4xf32>
   }

//-----
  gpu.func @store_with_offsets_chunk(%src: ui64) {
    %cst = arith.constant dense<[
      0,   8,  16,  24,  32,  40,  48,  56,
      64,  72,  80,  88,  96, 104, 112, 120,
      128, 136, 144, 152, 160, 168, 176, 184,
      192, 200, 208, 216, 224, 232, 240, 248
    ]> : vector<32xindex>

    %c17 = arith.constant 17: index
    %mask = vector.create_mask %c17: vector<32xi1>

    %st_vec = arith.constant dense<1023.>: vector<32x4xf32>
    xegpu.store %st_vec, %src[%cst], %mask {chunk_size = 4, layout = #xegpu.layout<inst_data = [16, 2]>, l1_hint = #xegpu.cache_hint<cached>} : vector<32x4xf32>, ui64, vector<32xindex>, vector<32xi1>
    gpu.return
  }

//-----
  gpu.func @load_nd_store_nd(%src: memref<256x318xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x318xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    %ld = xegpu.load_nd %tdesc[8, 16]: !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> -> vector<24x32xf32>
    xegpu.store_nd %ld, %tdesc[0, 0] : vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    gpu.return
  }

//-----
  //
  // Extract column tiles for the first row-tile:
  //
  // Perform sequential reduction for first tile (rows 0..15):
  //
  // Extract column tiles for the second row-tile:
  //
  // Perform sequential reduction for second tile (rows 16..31):
  gpu.func @multi_reduction_2d_last_dim(%src: vector<32x80xf32>, %acc: vector<32xf32>) -> vector<32xf32> {
    %0 = vector.multi_reduction <add>, %src, %acc {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} [1] : vector<32x80xf32> to vector<32xf32>
    gpu.return %0 : vector<32xf32>
  }

//-----
  // Reduction over multiple dimensions [1, 3] in a 4D vector.
  // source: <4x8x16x32xf32>, target shape: <2x4x16x16xf32>
  //
  //
  // First kept tile [0, 0]: extract 4 source tiles over reduced dims [1, 3]
  // Sequential reduction:
  //
  // Second kept tile [2, 0]:
  // Sequential reduction:
  gpu.func @multi_reduction_multi_dim(%src: vector<4x8x16x32xf32>, %acc: vector<4x16xf32>) -> vector<4x16xf32> {
    %0 = vector.multi_reduction <add>, %src, %acc {layout_operand_0 = #xegpu.layout<inst_data = [2, 4, 16, 16]>} [1, 3] : vector<4x8x16x32xf32> to vector<4x16xf32>
    gpu.return %0 : vector<4x16xf32>
  }

//-----
  // Reduction over dimension [0] in a 2D vector.
  // source: <48x32xf32>, target shape: <16x16xf32>
  //
  //
  // First column tile [0]: extract 3 source tiles over reduced dim [0]
  // Sequential reduction:
  //
  // Second column tile [16]:
  // Sequential reduction:
  gpu.func @multi_reduction_reduce_dim0(%src: vector<48x32xf32>, %acc: vector<32xf32>) -> vector<32xf32> {
    %0 = vector.multi_reduction <add>, %src, %acc {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} [0] : vector<48x32xf32> to vector<32xf32>
    gpu.return %0 : vector<32xf32>
  }

//-----
  // source: <32x16xf32>, target tile: <16x16xf32>
  // Verifies that the patterns works correctly when there is
  // no place for the sequential elementwise 'arith' reduction.
  //
  //
  // First row tile [0]: single source tile, no arith reduction
  //
  // Second row tile [16]: single source tile, no arith reduction
  gpu.func @multi_reduction_no_elwise(%src: vector<32x16xf32>, %acc: vector<32xf32>) -> vector<32xf32> {
    %0 = vector.multi_reduction <add>, %src, %acc {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} [1] : vector<32x16xf32> to vector<32xf32>
    gpu.return %0 : vector<32xf32>
  }

}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @create_nd_tdesc(%arg0: memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      gpu.return %0 : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
    }
    gpu.func @create_nd_tdesc_1d(%arg0: memref<64xf32>) -> !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>> {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<64xf32> -> !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>>
      gpu.return %0 : !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>>
    }
    gpu.func @prefetch_nd_tdesc(%arg0: memref<24x32xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      xegpu.prefetch_nd %0[0, 0]  : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      gpu.return
    }
    gpu.func @prefetch_nd_tdesc_1d(%arg0: memref<64xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<64xf32> -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      xegpu.prefetch_nd %0[0]  : !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      gpu.return
    }
    gpu.func @load_nd(%arg0: memref<24x32xf32>) -> vector<24x32xf32> {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %1 = xegpu.load_nd %0[0, 0]  : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> -> vector<24x32xf32>
      gpu.return %1 : vector<24x32xf32>
    }
    gpu.func @load_nd_1d(%arg0: memref<64xf32>) -> vector<64xf32> {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<64xf32> -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      %1 = xegpu.load_nd %0[0]  : !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>> -> vector<64xf32>
      gpu.return %1 : vector<64xf32>
    }
    gpu.func @store_nd(%arg0: memref<24x32xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %cst = arith.constant dense<9.000000e+00> : vector<24x32xf32>
      xegpu.store_nd %cst, %0[0, 0]  : vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      gpu.return
    }
    gpu.func @store_nd_1d(%arg0: memref<64xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<64xf32> -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      %cst = arith.constant dense<9.000000e+00> : vector<64xf32>
      xegpu.store_nd %cst, %0[0]  : vector<64xf32>, !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      gpu.return
    }
    gpu.func @createNd_loadNd_storeNd(%arg0: memref<24x32xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<24x32xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %cst = arith.constant dense<9.000000e+00> : vector<24x32xf32>
      %1 = xegpu.load_nd %0[0, 0]  : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> -> vector<24x32xf32>
      %2 = arith.addf %cst, %1 : vector<24x32xf32>
      xegpu.store_nd %2, %0[0, 0]  : vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      gpu.return
    }
    gpu.func @dpas(%arg0: vector<32x32xf16>, %arg1: vector<32x32xf16>) -> vector<32x32xf32> {
      %0 = xegpu.dpas %arg0, %arg1 : vector<32x32xf16>, vector<32x32xf16> -> vector<32x32xf32>
      gpu.return %0 : vector<32x32xf32>
    }
    gpu.func @load_with_offsets(%arg0: ui64) -> vector<32xf32> {
      %cst = arith.constant dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>
      %c17 = arith.constant 17 : index
      %0 = vector.create_mask %c17 : vector<32xi1>
      %1 = xegpu.load %arg0[%cst], %0 <{chunk_size = 1 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16]>}> : ui64, vector<32xindex>, vector<32xi1> -> vector<32xf32>
      gpu.return %1 : vector<32xf32>
    }
    gpu.func @store_with_offsets(%arg0: ui64) {
      %cst = arith.constant dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>
      %c17 = arith.constant 17 : index
      %0 = vector.create_mask %c17 : vector<32xi1>
      %cst_0 = arith.constant dense<1.023000e+03> : vector<32xf32>
      xegpu.store %cst_0, %arg0[%cst], %0 <{chunk_size = 1 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16]>}> : vector<32xf32>, ui64, vector<32xindex>, vector<32xi1>
      gpu.return
    }
    gpu.func @load_with_offsets_chunk(%arg0: ui64) -> vector<32x4xf32> {
      %cst = arith.constant dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>
      %c17 = arith.constant 17 : index
      %0 = vector.create_mask %c17 : vector<32xi1>
      %1 = xegpu.load %arg0[%cst], %0 <{chunk_size = 4 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16, 2]>}> : ui64, vector<32xindex>, vector<32xi1> -> vector<32x4xf32>
      gpu.return %1 : vector<32x4xf32>
    }
    gpu.func @store_with_offsets_chunk(%arg0: ui64) {
      %cst = arith.constant dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>
      %c17 = arith.constant 17 : index
      %0 = vector.create_mask %c17 : vector<32xi1>
      %cst_0 = arith.constant dense<1.023000e+03> : vector<32x4xf32>
      xegpu.store %cst_0, %arg0[%cst], %0 <{chunk_size = 4 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16, 2]>}> : vector<32x4xf32>, ui64, vector<32xindex>, vector<32xi1>
      gpu.return
    }
    gpu.func @load_nd_store_nd(%arg0: memref<256x318xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x318xf32> -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %1 = xegpu.load_nd %0[8, 16]  : !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>> -> vector<24x32xf32>
      xegpu.store_nd %1, %0[0, 0]  : vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      gpu.return
    }
    gpu.func @multi_reduction_2d_last_dim(%arg0: vector<32x80xf32>, %arg1: vector<32xf32>) -> vector<32xf32> {
      %0 = vector.multi_reduction <add>, %arg0, %arg1 {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} [1] : vector<32x80xf32> to vector<32xf32>
      gpu.return %0 : vector<32xf32>
    }
    gpu.func @multi_reduction_multi_dim(%arg0: vector<4x8x16x32xf32>, %arg1: vector<4x16xf32>) -> vector<4x16xf32> {
      %0 = vector.multi_reduction <add>, %arg0, %arg1 {layout_operand_0 = #xegpu.layout<inst_data = [2, 4, 16, 16]>} [1, 3] : vector<4x8x16x32xf32> to vector<4x16xf32>
      gpu.return %0 : vector<4x16xf32>
    }
    gpu.func @multi_reduction_reduce_dim0(%arg0: vector<48x32xf32>, %arg1: vector<32xf32>) -> vector<32xf32> {
      %0 = vector.multi_reduction <add>, %arg0, %arg1 {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} [0] : vector<48x32xf32> to vector<32xf32>
      gpu.return %0 : vector<32xf32>
    }
    gpu.func @multi_reduction_no_elwise(%arg0: vector<32x16xf32>, %arg1: vector<32xf32>) -> vector<32xf32> {
      %0 = vector.multi_reduction <add>, %arg0, %arg1 {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} [1] : vector<32x16xf32> to vector<32xf32>
      gpu.return %0 : vector<32xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>}> ({
    ^bb0(%arg23: memref<24x32xf32>):
      %38 = "xegpu.create_nd_tdesc"(%arg23) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      "gpu.return"(%38) : (!xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> ()
    }) {sym_name = "create_nd_tdesc"} : () -> ()
    "gpu.func"() <{function_type = (memref<64xf32>) -> !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>>}> ({
    ^bb0(%arg22: memref<64xf32>):
      %37 = "xegpu.create_nd_tdesc"(%arg22) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<64xf32>) -> !xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>>
      "gpu.return"(%37) : (!xegpu.tensor_desc<32xf32, #xegpu.layout<inst_data = [16]>>) -> ()
    }) {sym_name = "create_nd_tdesc_1d"} : () -> ()
    "gpu.func"() <{function_type = (memref<24x32xf32>) -> ()}> ({
    ^bb0(%arg21: memref<24x32xf32>):
      %36 = "xegpu.create_nd_tdesc"(%arg21) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      "xegpu.prefetch_nd"(%36) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_nd_tdesc"} : () -> ()
    "gpu.func"() <{function_type = (memref<64xf32>) -> ()}> ({
    ^bb0(%arg20: memref<64xf32>):
      %35 = "xegpu.create_nd_tdesc"(%arg20) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<64xf32>) -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      "xegpu.prefetch_nd"(%35) <{const_offsets = array<i64: 0>}> : (!xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_nd_tdesc_1d"} : () -> ()
    "gpu.func"() <{function_type = (memref<24x32xf32>) -> vector<24x32xf32>}> ({
    ^bb0(%arg19: memref<24x32xf32>):
      %33 = "xegpu.create_nd_tdesc"(%arg19) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %34 = "xegpu.load_nd"(%33) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> vector<24x32xf32>
      "gpu.return"(%34) : (vector<24x32xf32>) -> ()
    }) {sym_name = "load_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<64xf32>) -> vector<64xf32>}> ({
    ^bb0(%arg18: memref<64xf32>):
      %31 = "xegpu.create_nd_tdesc"(%arg18) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<64xf32>) -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      %32 = "xegpu.load_nd"(%31) <{const_offsets = array<i64: 0>}> : (!xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>) -> vector<64xf32>
      "gpu.return"(%32) : (vector<64xf32>) -> ()
    }) {sym_name = "load_nd_1d"} : () -> ()
    "gpu.func"() <{function_type = (memref<24x32xf32>) -> ()}> ({
    ^bb0(%arg17: memref<24x32xf32>):
      %29 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %30 = "arith.constant"() <{value = dense<9.000000e+00> : vector<24x32xf32>}> : () -> vector<24x32xf32>
      "xegpu.store_nd"(%30, %29) <{const_offsets = array<i64: 0, 0>}> : (vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<64xf32>) -> ()}> ({
    ^bb0(%arg16: memref<64xf32>):
      %27 = "xegpu.create_nd_tdesc"(%arg16) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<64xf32>) -> !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>
      %28 = "arith.constant"() <{value = dense<9.000000e+00> : vector<64xf32>}> : () -> vector<64xf32>
      "xegpu.store_nd"(%28, %27) <{const_offsets = array<i64: 0>}> : (vector<64xf32>, !xegpu.tensor_desc<64xf32, #xegpu.layout<inst_data = [16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_nd_1d"} : () -> ()
    "gpu.func"() <{function_type = (memref<24x32xf32>) -> ()}> ({
    ^bb0(%arg15: memref<24x32xf32>):
      %23 = "xegpu.create_nd_tdesc"(%arg15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<24x32xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %24 = "arith.constant"() <{value = dense<9.000000e+00> : vector<24x32xf32>}> : () -> vector<24x32xf32>
      %25 = "xegpu.load_nd"(%23) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> vector<24x32xf32>
      %26 = "arith.addf"(%24, %25) <{fastmath = #arith.fastmath<none>}> : (vector<24x32xf32>, vector<24x32xf32>) -> vector<24x32xf32>
      "xegpu.store_nd"(%26, %23) <{const_offsets = array<i64: 0, 0>}> : (vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "createNd_loadNd_storeNd"} : () -> ()
    "gpu.func"() <{function_type = (vector<32x32xf16>, vector<32x32xf16>) -> vector<32x32xf32>}> ({
    ^bb0(%arg13: vector<32x32xf16>, %arg14: vector<32x32xf16>):
      %22 = "xegpu.dpas"(%arg13, %arg14) : (vector<32x32xf16>, vector<32x32xf16>) -> vector<32x32xf32>
      "gpu.return"(%22) : (vector<32x32xf32>) -> ()
    }) {sym_name = "dpas"} : () -> ()
    "gpu.func"() <{function_type = (ui64) -> vector<32xf32>}> ({
    ^bb0(%arg12: ui64):
      %18 = "arith.constant"() <{value = dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>}> : () -> vector<32xindex>
      %19 = "arith.constant"() <{value = 17 : index}> : () -> index
      %20 = "vector.create_mask"(%19) : (index) -> vector<32xi1>
      %21 = "xegpu.load"(%arg12, %18, %20) <{chunk_size = 1 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16]>}> : (ui64, vector<32xindex>, vector<32xi1>) -> vector<32xf32>
      "gpu.return"(%21) : (vector<32xf32>) -> ()
    }) {sym_name = "load_with_offsets"} : () -> ()
    "gpu.func"() <{function_type = (ui64) -> ()}> ({
    ^bb0(%arg11: ui64):
      %14 = "arith.constant"() <{value = dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>}> : () -> vector<32xindex>
      %15 = "arith.constant"() <{value = 17 : index}> : () -> index
      %16 = "vector.create_mask"(%15) : (index) -> vector<32xi1>
      %17 = "arith.constant"() <{value = dense<1.023000e+03> : vector<32xf32>}> : () -> vector<32xf32>
      "xegpu.store"(%17, %arg11, %14, %16) <{chunk_size = 1 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16]>}> : (vector<32xf32>, ui64, vector<32xindex>, vector<32xi1>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_with_offsets"} : () -> ()
    "gpu.func"() <{function_type = (ui64) -> vector<32x4xf32>}> ({
    ^bb0(%arg10: ui64):
      %10 = "arith.constant"() <{value = dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>}> : () -> vector<32xindex>
      %11 = "arith.constant"() <{value = 17 : index}> : () -> index
      %12 = "vector.create_mask"(%11) : (index) -> vector<32xi1>
      %13 = "xegpu.load"(%arg10, %10, %12) <{chunk_size = 4 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16, 2]>}> : (ui64, vector<32xindex>, vector<32xi1>) -> vector<32x4xf32>
      "gpu.return"(%13) : (vector<32x4xf32>) -> ()
    }) {sym_name = "load_with_offsets_chunk"} : () -> ()
    "gpu.func"() <{function_type = (ui64) -> ()}> ({
    ^bb0(%arg9: ui64):
      %6 = "arith.constant"() <{value = dense<[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 184, 192, 200, 208, 216, 224, 232, 240, 248]> : vector<32xindex>}> : () -> vector<32xindex>
      %7 = "arith.constant"() <{value = 17 : index}> : () -> index
      %8 = "vector.create_mask"(%7) : (index) -> vector<32xi1>
      %9 = "arith.constant"() <{value = dense<1.023000e+03> : vector<32x4xf32>}> : () -> vector<32x4xf32>
      "xegpu.store"(%9, %arg9, %6, %8) <{chunk_size = 4 : i64, l1_hint = #xegpu.cache_hint<cached>, layout = #xegpu.layout<inst_data = [16, 2]>}> : (vector<32x4xf32>, ui64, vector<32xindex>, vector<32xi1>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_with_offsets_chunk"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x318xf32>) -> ()}> ({
    ^bb0(%arg8: memref<256x318xf32>):
      %4 = "xegpu.create_nd_tdesc"(%arg8) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x318xf32>) -> !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>
      %5 = "xegpu.load_nd"(%4) <{const_offsets = array<i64: 8, 16>}> : (!xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> vector<24x32xf32>
      "xegpu.store_nd"(%5, %4) <{const_offsets = array<i64: 0, 0>}> : (vector<24x32xf32>, !xegpu.tensor_desc<24x32xf32, #xegpu.layout<inst_data = [8, 16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "load_nd_store_nd"} : () -> ()
    "gpu.func"() <{function_type = (vector<32x80xf32>, vector<32xf32>) -> vector<32xf32>}> ({
    ^bb0(%arg6: vector<32x80xf32>, %arg7: vector<32xf32>):
      %3 = "vector.multi_reduction"(%arg6, %arg7) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} : (vector<32x80xf32>, vector<32xf32>) -> vector<32xf32>
      "gpu.return"(%3) : (vector<32xf32>) -> ()
    }) {sym_name = "multi_reduction_2d_last_dim"} : () -> ()
    "gpu.func"() <{function_type = (vector<4x8x16x32xf32>, vector<4x16xf32>) -> vector<4x16xf32>}> ({
    ^bb0(%arg4: vector<4x8x16x32xf32>, %arg5: vector<4x16xf32>):
      %2 = "vector.multi_reduction"(%arg4, %arg5) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1, 3>}> {layout_operand_0 = #xegpu.layout<inst_data = [2, 4, 16, 16]>} : (vector<4x8x16x32xf32>, vector<4x16xf32>) -> vector<4x16xf32>
      "gpu.return"(%2) : (vector<4x16xf32>) -> ()
    }) {sym_name = "multi_reduction_multi_dim"} : () -> ()
    "gpu.func"() <{function_type = (vector<48x32xf32>, vector<32xf32>) -> vector<32xf32>}> ({
    ^bb0(%arg2: vector<48x32xf32>, %arg3: vector<32xf32>):
      %1 = "vector.multi_reduction"(%arg2, %arg3) <{kind = #vector.kind<add>, reduction_dims = array<i64: 0>}> {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} : (vector<48x32xf32>, vector<32xf32>) -> vector<32xf32>
      "gpu.return"(%1) : (vector<32xf32>) -> ()
    }) {sym_name = "multi_reduction_reduce_dim0"} : () -> ()
    "gpu.func"() <{function_type = (vector<32x16xf32>, vector<32xf32>) -> vector<32xf32>}> ({
    ^bb0(%arg0: vector<32x16xf32>, %arg1: vector<32xf32>):
      %0 = "vector.multi_reduction"(%arg0, %arg1) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> {layout_operand_0 = #xegpu.layout<inst_data = [16, 16]>} : (vector<32x16xf32>, vector<32xf32>) -> vector<32xf32>
      "gpu.return"(%0) : (vector<32xf32>) -> ()
    }) {sym_name = "multi_reduction_no_elwise"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_3 {
            input: r#"gpu.module @test {
func.func @dpas_mx_fp4(%arg0: memref<8x64xf4E2M1FN>, %arg1: memref<64x16xf4E2M1FN>, %arg2: memref<8x16xbf16>,
    %arg3: memref<8x2xf8E8M0FNU>, %arg4: memref<2x16xf8E8M0FNU>) {
  %c0 = arith.constant 0 : index
  %cst = arith.constant dense<0.000000e+00> : vector<8x16xbf16>
  %0 = xegpu.create_nd_tdesc %arg0 : memref<8x64xf4E2M1FN> -> !xegpu.tensor_desc<8x64xf4E2M1FN>
  %1 = xegpu.create_nd_tdesc %arg1 : memref<64x16xf4E2M1FN> -> !xegpu.tensor_desc<64x16xf4E2M1FN>
  %2 = xegpu.load_nd %0[0, 0] : !xegpu.tensor_desc<8x64xf4E2M1FN> -> vector<8x64xf4E2M1FN>
  %3 = xegpu.load_nd %1[0, 0] : !xegpu.tensor_desc<64x16xf4E2M1FN> -> vector<64x16xf4E2M1FN>
  %4 = xegpu.create_nd_tdesc %arg3 : memref<8x2xf8E8M0FNU> -> !xegpu.tensor_desc<8x2xf8E8M0FNU>
  %5 = xegpu.load_nd %4[0, 0] : !xegpu.tensor_desc<8x2xf8E8M0FNU> -> vector<8x2xf8E8M0FNU>
  %6 = xegpu.create_nd_tdesc %arg4 : memref<2x16xf8E8M0FNU> -> !xegpu.tensor_desc<2x16xf8E8M0FNU>
  %7 = xegpu.load_nd %6[0, 0] : !xegpu.tensor_desc<2x16xf8E8M0FNU> -> vector<2x16xf8E8M0FNU>
  %8 = xegpu.dpas_mx %2, %3, %cst scale_a = %5 scale_b = %7 : (vector<8x64xf4E2M1FN>, vector<64x16xf4E2M1FN>, vector<8x16xbf16>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xbf16>
  %9 = xegpu.create_nd_tdesc %arg2 : memref<8x16xbf16> -> !xegpu.tensor_desc<8x16xbf16>
  xegpu.store_nd %8, %9[0, 0] : vector<8x16xbf16>, !xegpu.tensor_desc<8x16xbf16>
  return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    func.func @dpas_mx_fp4(%arg0: memref<8x64xf4E2M1FN>, %arg1: memref<64x16xf4E2M1FN>, %arg2: memref<8x16xbf16>, %arg3: memref<8x2xf8E8M0FNU>, %arg4: memref<2x16xf8E8M0FNU>) {
      %c0 = arith.constant 0 : index
      %cst = arith.constant dense<0.000000e+00> : vector<8x16xbf16>
      %0 = xegpu.create_nd_tdesc %arg0 : memref<8x64xf4E2M1FN> -> !xegpu.tensor_desc<8x64xf4E2M1FN>
      %1 = xegpu.create_nd_tdesc %arg1 : memref<64x16xf4E2M1FN> -> !xegpu.tensor_desc<64x16xf4E2M1FN>
      %2 = xegpu.load_nd %0[0, 0]  : !xegpu.tensor_desc<8x64xf4E2M1FN> -> vector<8x64xf4E2M1FN>
      %3 = xegpu.load_nd %1[0, 0]  : !xegpu.tensor_desc<64x16xf4E2M1FN> -> vector<64x16xf4E2M1FN>
      %4 = xegpu.create_nd_tdesc %arg3 : memref<8x2xf8E8M0FNU> -> !xegpu.tensor_desc<8x2xf8E8M0FNU>
      %5 = xegpu.load_nd %4[0, 0]  : !xegpu.tensor_desc<8x2xf8E8M0FNU> -> vector<8x2xf8E8M0FNU>
      %6 = xegpu.create_nd_tdesc %arg4 : memref<2x16xf8E8M0FNU> -> !xegpu.tensor_desc<2x16xf8E8M0FNU>
      %7 = xegpu.load_nd %6[0, 0]  : !xegpu.tensor_desc<2x16xf8E8M0FNU> -> vector<2x16xf8E8M0FNU>
      %8 = xegpu.dpas_mx %2, %3, %cst scale_a = %5 scale_b = %7 : (vector<8x64xf4E2M1FN>, vector<64x16xf4E2M1FN>, vector<8x16xbf16>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xbf16>
      %9 = xegpu.create_nd_tdesc %arg2 : memref<8x16xbf16> -> !xegpu.tensor_desc<8x16xbf16>
      xegpu.store_nd %8, %9[0, 0]  : vector<8x16xbf16>, !xegpu.tensor_desc<8x16xbf16>
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "func.func"() <{function_type = (memref<8x64xf4E2M1FN>, memref<64x16xf4E2M1FN>, memref<8x16xbf16>, memref<8x2xf8E8M0FNU>, memref<2x16xf8E8M0FNU>) -> (), sym_name = "dpas_mx_fp4"}> ({
    ^bb0(%arg0: memref<8x64xf4E2M1FN>, %arg1: memref<64x16xf4E2M1FN>, %arg2: memref<8x16xbf16>, %arg3: memref<8x2xf8E8M0FNU>, %arg4: memref<2x16xf8E8M0FNU>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8x16xbf16>}> : () -> vector<8x16xbf16>
      %2 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x64xf4E2M1FN>) -> !xegpu.tensor_desc<8x64xf4E2M1FN>
      %3 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<64x16xf4E2M1FN>) -> !xegpu.tensor_desc<64x16xf4E2M1FN>
      %4 = "xegpu.load_nd"(%2) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<8x64xf4E2M1FN>) -> vector<8x64xf4E2M1FN>
      %5 = "xegpu.load_nd"(%3) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<64x16xf4E2M1FN>) -> vector<64x16xf4E2M1FN>
      %6 = "xegpu.create_nd_tdesc"(%arg3) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x2xf8E8M0FNU>) -> !xegpu.tensor_desc<8x2xf8E8M0FNU>
      %7 = "xegpu.load_nd"(%6) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<8x2xf8E8M0FNU>) -> vector<8x2xf8E8M0FNU>
      %8 = "xegpu.create_nd_tdesc"(%arg4) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<2x16xf8E8M0FNU>) -> !xegpu.tensor_desc<2x16xf8E8M0FNU>
      %9 = "xegpu.load_nd"(%8) <{const_offsets = array<i64: 0, 0>}> : (!xegpu.tensor_desc<2x16xf8E8M0FNU>) -> vector<2x16xf8E8M0FNU>
      %10 = "xegpu.dpas_mx"(%4, %5, %1, %7, %9) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (vector<8x64xf4E2M1FN>, vector<64x16xf4E2M1FN>, vector<8x16xbf16>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xbf16>
      %11 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<8x16xbf16>) -> !xegpu.tensor_desc<8x16xbf16>
      "xegpu.store_nd"(%10, %11) <{const_offsets = array<i64: 0, 0>}> : (vector<8x16xbf16>, !xegpu.tensor_desc<8x16xbf16>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_4 {
            input: r#"#layout_1d = #xegpu.layout<sg_layout = [16], sg_data = [256], inst_data = [16], lane_layout = [16], lane_data = [1]>
#layout_2d = #xegpu.layout<sg_layout = [4, 4], sg_data = [16, 32], inst_data = [1, 16], lane_layout = [1, 16], lane_data = [1, 1]>

gpu.module @test {

  gpu.func @test_load_store_matrix_1d(%src: memref<8192xi8, 3>) {
    %c0 = arith.constant 0 : index
    %mdesc = xegpu.create_mem_desc %src : memref<8192xi8, 3> -> !xegpu.mem_desc<4096xbf16>
    %data = xegpu.load_matrix %mdesc[%c0] {layout = #layout_1d} : !xegpu.mem_desc<4096xbf16>, index -> vector<4096xbf16>
    xegpu.store_matrix %data, %mdesc[%c0] {layout = #layout_1d} : vector<4096xbf16>, !xegpu.mem_desc<4096xbf16>, index
    gpu.return
  }

  gpu.func @test_load_store_matrix_2d(%src: memref<16384xi8, 3>) {
    %c0 = arith.constant 0 : index
    %mdesc = xegpu.create_mem_desc %src : memref<16384xi8, 3> -> !xegpu.mem_desc<64x128xbf16>
    %data = xegpu.load_matrix %mdesc[%c0, %c0] {layout = #layout_2d} : !xegpu.mem_desc<64x128xbf16>, index, index -> vector<64x128xbf16>
    xegpu.store_matrix %data, %mdesc[%c0, %c0] {layout = #layout_2d} : vector<64x128xbf16>, !xegpu.mem_desc<64x128xbf16>, index, index
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @test_load_store_matrix_1d(%arg0: memref<8192xi8, 3>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_mem_desc %arg0 : memref<8192xi8, 3> -> !xegpu.mem_desc<4096xbf16>
      %1 = xegpu.load_matrix %0[%c0] <{layout = #xegpu.layout<sg_layout = [16], sg_data = [256], inst_data = [16], lane_layout = [16], lane_data = [1]>}>: !xegpu.mem_desc<4096xbf16>, index -> vector<4096xbf16>
      xegpu.store_matrix %1, %0[%c0] <{layout = #xegpu.layout<sg_layout = [16], sg_data = [256], inst_data = [16], lane_layout = [16], lane_data = [1]>}>: vector<4096xbf16>, !xegpu.mem_desc<4096xbf16>, index
      gpu.return
    }
    gpu.func @test_load_store_matrix_2d(%arg0: memref<16384xi8, 3>) {
      %c0 = arith.constant 0 : index
      %0 = xegpu.create_mem_desc %arg0 : memref<16384xi8, 3> -> !xegpu.mem_desc<64x128xbf16>
      %1 = xegpu.load_matrix %0[%c0, %c0] <{layout = #xegpu.layout<sg_layout = [4, 4], sg_data = [16, 32], inst_data = [1, 16], lane_layout = [1, 16], lane_data = [1, 1]>}>: !xegpu.mem_desc<64x128xbf16>, index, index -> vector<64x128xbf16>
      xegpu.store_matrix %1, %0[%c0, %c0] <{layout = #xegpu.layout<sg_layout = [4, 4], sg_data = [16, 32], inst_data = [1, 16], lane_layout = [1, 16], lane_data = [1, 1]>}>: vector<64x128xbf16>, !xegpu.mem_desc<64x128xbf16>, index, index
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (memref<8192xi8, 3>) -> ()}> ({
    ^bb0(%arg1: memref<8192xi8, 3>):
      %3 = "arith.constant"() <{value = 0 : index}> : () -> index
      %4 = "xegpu.create_mem_desc"(%arg1) : (memref<8192xi8, 3>) -> !xegpu.mem_desc<4096xbf16>
      %5 = "xegpu.load_matrix"(%4, %3) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [16], sg_data = [256], inst_data = [16], lane_layout = [16], lane_data = [1]>}> : (!xegpu.mem_desc<4096xbf16>, index) -> vector<4096xbf16>
      "xegpu.store_matrix"(%5, %4, %3) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [16], sg_data = [256], inst_data = [16], lane_layout = [16], lane_data = [1]>}> : (vector<4096xbf16>, !xegpu.mem_desc<4096xbf16>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "test_load_store_matrix_1d"} : () -> ()
    "gpu.func"() <{function_type = (memref<16384xi8, 3>) -> ()}> ({
    ^bb0(%arg0: memref<16384xi8, 3>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "xegpu.create_mem_desc"(%arg0) : (memref<16384xi8, 3>) -> !xegpu.mem_desc<64x128xbf16>
      %2 = "xegpu.load_matrix"(%1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [4, 4], sg_data = [16, 32], inst_data = [1, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.mem_desc<64x128xbf16>, index, index) -> vector<64x128xbf16>
      "xegpu.store_matrix"(%2, %1, %0, %0) <{const_offsets = array<i64: -9223372036854775808, -9223372036854775808>, layout = #xegpu.layout<sg_layout = [4, 4], sg_data = [16, 32], inst_data = [1, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<64x128xbf16>, !xegpu.mem_desc<64x128xbf16>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "test_load_store_matrix_2d"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_5 {
            input: r#"gpu.module @test {
gpu.func @prefetch_i64_src_value_offset(%src: i64, %offset: vector<1xindex>) {
  xegpu.prefetch %src[%offset] <{offset_align_byte=4, l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}>
      : i64, vector<1xindex>
  gpu.return
}
}
"#,
            custom: r#"module {
  gpu.module @test {
    gpu.func @prefetch_i64_src_value_offset(%arg0: i64, %arg1: vector<1xindex>) {
      xegpu.prefetch %arg0[%arg1] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, offset_align_byte = 4 : i64}> : i64, vector<1xindex>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test"}> ({
    "gpu.func"() <{function_type = (i64, vector<1xindex>) -> ()}> ({
    ^bb0(%arg0: i64, %arg1: vector<1xindex>):
      "xegpu.prefetch"(%arg0, %arg1) <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>, offset_align_byte = 4 : i64}> : (i64, vector<1xindex>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_i64_src_value_offset"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_6 {
            input: r#"gpu.module @fence_check {
    gpu.func @fence(%dst: memref<8x16xf32, 1>) kernel {
        %tid_x = gpu.thread_id x
        %tid_x_i32 = arith.index_cast %tid_x : index to i32
        %tid_x_f32 = arith.sitofp %tid_x_i32 : i32 to f32

        xegpu.fence memory_kind = global, fence_scope = workgroup
        %c0 = arith.constant 0 : index
        memref.store %tid_x_f32, %dst[%c0, %c0] : memref<8x16xf32, 1>
        gpu.return
    }
}
"#,
            custom: r#"module {
  gpu.module @fence_check {
    gpu.func @fence(%arg0: memref<8x16xf32, 1>) kernel {
      %thread_id_x = gpu.thread_id x
      %0 = arith.index_cast %thread_id_x : index to i32
      %1 = arith.sitofp %0 : i32 to f32
      xegpu.fence memory_kind = global, fence_scope = workgroup
      %c0 = arith.constant 0 : index
      memref.store %1, %arg0[%c0, %c0] : memref<8x16xf32, 1>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "fence_check"}> ({
    "gpu.func"() <{function_type = (memref<8x16xf32, 1>) -> (), kernel}> ({
    ^bb0(%arg0: memref<8x16xf32, 1>):
      %0 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %1 = "arith.index_cast"(%0) : (index) -> i32
      %2 = "arith.sitofp"(%1) : (i32) -> f32
      "xegpu.fence"() <{fence_scope = #xegpu<fence_scope workgroup>, memory_kind = #xegpu<memory_space global>}> : () -> ()
      %3 = "arith.constant"() <{value = 0 : index}> : () -> index
      "memref.store"(%2, %arg0, %3, %3) : (f32, memref<8x16xf32, 1>, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "fence"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_7 {
            input: r#"func.func @f() {
  "xegpu.alloc_nbarrier"() <{nbarrier_num = 0 : i64}> : () -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    xegpu.alloc_nbarrier 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    "xegpu.alloc_nbarrier"() <{nbarrier_num = 0 : i64}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_0 {
            input: r#"gpu.module @test_distribution {
  gpu.func @create_nd_tdesc(%src: memref<256x128xf32>) {
      %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
  }

  gpu.func @load_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    gpu.return
  }

  gpu.func @store_nd_with_offset(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    xegpu.store_nd %load, %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @prefetch_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    xegpu.prefetch_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @dpas(%a: memref<256x128xf16>, %b: memref<128x256xf16>) {
    %tdesc_a = xegpu.create_nd_tdesc %a : memref<256x128xf16>
      -> !xegpu.tensor_desc<256x128xf16>
    %load_a =  xegpu.load_nd %tdesc_a[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf16>
      -> vector<256x128xf16>
    %tdesc_b = xegpu.create_nd_tdesc %b : memref<128x256xf16>
      -> !xegpu.tensor_desc<128x256xf16>
    %load_b =  xegpu.load_nd %tdesc_b[0, 0] {layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}
      : !xegpu.tensor_desc<128x256xf16>
      -> vector<128x256xf16>
    %dpas = xegpu.dpas %load_a, %load_b
       {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>,
        layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>,
        layout_cd =  #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
    gpu.return
  }

  gpu.func @vector_reduce_dim_1(%src: memref<256x64xf32>) {
    %cst = arith.constant dense<1.0> : vector<256xf32>
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x64xf32>
      -> !xegpu.tensor_desc<256x64xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}
      : !xegpu.tensor_desc<256x64xf32>
      -> vector<256x64xf32>
    %reduce = vector.multi_reduction <add>, %load, %cst [1]
      : vector<256x64xf32> to vector<256xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>
      }> : vector<256xf32>
    gpu.return
  }

  gpu.func @non_splat_constant() {
    %cst_2 = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>,
        target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>
      }> : vector<32x1xindex>    
    gpu.return
  }

  gpu.func @vector_transpose(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order =[0, 1]>}
        : !xegpu.tensor_desc<256x128xf32>
        -> vector<256x128xf32>
    %trans = vector.transpose %load, [1, 0]
    : vector<256x128xf32> to vector<128x256xf32>
    %anchor = xegpu.convert_layout %trans
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>
      }> : vector<128x256xf32>
      gpu.return
  }

  gpu.func @vector_mask_2D() {
    %constant_mask = vector.constant_mask [16, 16] : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @vector_create_mask_2D() {
    %cst16 = arith.constant 16 : index
    %constant_mask = vector.create_mask %cst16, %cst16 : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
    %cst_0 = arith.constant dense<0xFF800000> : vector<256xf32>
    %block_id_x = gpu.block_id x
    %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    %1 = xegpu.load_nd %0[%block_id_x, 0] {layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}  : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
    %2 = vector.multi_reduction <maxnumf>, %1, %cst_0 [1] : vector<256x128xf32> to vector<256xf32>
    %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
    %4 = vector.broadcast %3 : vector<256x1xf32>to vector<256x128xf32>
    %9 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    xegpu.store_nd %4, %9[%block_id_x, 0] <{layout =#xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}>: vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    gpu.return
  }

  gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
    //
    //
    // Local reductions
    //
    // Shape cast for SLM store
    //
    // SLM allocation and mem_desc
    //
    // Store to SLM
    //
    // Load from SLM
    //
    // Final reduction

    %offset = arith.constant dense<0> : vector<8x256xindex>
    %acc = arith.constant dense<0.000000e+00> : vector<8xf32>
    %mask = arith.constant dense<true> : vector<8x256xi1>
    %val = xegpu.load %arg0[%offset], %mask <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
    %reduce = vector.multi_reduction <add>, %val, %acc [1] : vector<8x256xf32> to vector<8xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>
      }> : vector<8xf32>
    gpu.return
  }

  gpu.func @splat_constant() {
    %cst_2 = arith.constant dense<0> : vector<8xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>,
        target_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>
      }> : vector<8xindex>
    gpu.return
  }

  gpu.func @step_broadcast() {
    %2 = vector.step : vector<8xindex>
    %bcast = vector.broadcast %2 : vector<8xindex> to vector<256x8xindex>
    %anchor = xegpu.convert_layout %bcast
      <{
        input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>,
        target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>
      }> : vector<256x8xindex>
    gpu.return
  }

  gpu.func @create_nd_tdesc_with_shared_data(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
    gpu.return
  }

  gpu.func @broadcast(%src: memref<128x1xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<128x1xf32>
      -> !xegpu.tensor_desc<128x1xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout =  #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<128x1xf32>
      -> vector<128x1xf32>
    %broadcast = vector.broadcast %load
      : vector<128x1xf32> to vector<128x64xf32>
    %anchor = xegpu.convert_layout %broadcast
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>
      }> : vector<128x64xf32>
    gpu.return
  }

  gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %c0 = arith.constant 0 : index
    %c256 = arith.constant 256 : index
    %c1024 = arith.constant 1024 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    scf.for %arg2 = %c0 to %c1024 step %c256 {
      %3 = xegpu.load_nd %0[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      xegpu.store_nd %3, %1[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    }
    gpu.return
  }

  gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1_i32 = arith.constant 1 : i32
    %c10_i32 = arith.constant 10 : i32
    %c0_i32 = arith.constant 0 : i32
    %c256 = arith.constant 256 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.load_nd %0[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
      %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
      scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
    } do {
    ^bb0(%arg2: vector<256xf32>, %arg3: i32):
      xegpu.store_nd %arg2, %2[0] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      %4 = arith.addi %arg3, %c1_i32 : i32
      %6 = xegpu.load_nd %0[%c256] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %6, %4 : vector<256xf32>, i32
    }
    xegpu.store_nd %3#0, %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %0 = gpu.subgroup_id : index
    %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3 = arith.cmpi eq, %0, %c10 : index
    %4 = scf.if %3 -> (vector<256xf32>) {
      %5 = xegpu.load_nd %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    } else {
      %5 = xegpu.load_nd %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    }
    xegpu.store_nd %4, %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %id = gpu.subgroup_id : index

    %t = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    %d = xegpu.load_nd %t[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}: !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>

    %0 = arith.cmpi eq, %id, %c10 : index
    %1 = scf.if %0 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
      %2 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %2 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    } else {
      %3 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %3 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    }
    xegpu.store_nd %d, %1[0] : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    gpu.return
  }

  gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
    %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
    %1 = xegpu.load_nd %0[0, 0] {layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>} : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
    %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>,
                                   target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
    gpu.return
  }

}
"#,
            custom: r#"module {
  gpu.module @test_distribution {
    gpu.func @create_nd_tdesc(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
    }
    gpu.func @load_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      gpu.return
    }
    gpu.func @store_nd_with_offset(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      xegpu.store_nd %1, %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @prefetch_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      xegpu.prefetch_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @dpas(%arg0: memref<256x128xf16>, %arg1: memref<128x256xf16>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf16> -> !xegpu.tensor_desc<256x128xf16>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf16> -> vector<256x128xf16>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<128x256xf16> -> !xegpu.tensor_desc<128x256xf16>
      %3 = xegpu.load_nd %2[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : !xegpu.tensor_desc<128x256xf16> -> vector<128x256xf16>
      %4 = xegpu.dpas %1, %3 {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>} : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
      gpu.return
    }
    gpu.func @vector_reduce_dim_1(%arg0: memref<256x64xf32>) {
      %cst = arith.constant dense<1.000000e+00> : vector<256xf32>
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x64xf32> -> !xegpu.tensor_desc<256x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : !xegpu.tensor_desc<256x64xf32> -> vector<256x64xf32>
      %2 = vector.multi_reduction <add>, %1, %cst [1] : vector<256x64xf32> to vector<256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : vector<256xf32>
      gpu.return
    }
    gpu.func @non_splat_constant() {
      %cst = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : vector<32x1xindex>
      gpu.return
    }
    gpu.func @vector_transpose(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      %2 = vector.transpose %1, [1, 0] : vector<256x128xf32> to vector<128x256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<128x256xf32>
      gpu.return
    }
    gpu.func @vector_mask_2D() {
      %0 = vector.constant_mask [16, 16] : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @vector_create_mask_2D() {
      %c16 = arith.constant 16 : index
      %0 = vector.create_mask %c16, %c16 : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
      %cst = arith.constant dense<0xFF800000> : vector<256xf32>
      %block_id_x = gpu.block_id x
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %1 = xegpu.load_nd %0[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
      %2 = vector.multi_reduction <maxnumf>, %1, %cst [1] : vector<256x128xf32> to vector<256xf32>
      %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
      %4 = vector.broadcast %3 : vector<256x1xf32> to vector<256x128xf32>
      %5 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      xegpu.store_nd %4, %5[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      gpu.return
    }
    gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
      %cst = arith.constant dense<0> : vector<8x256xindex>
      %cst_0 = arith.constant dense<0.000000e+00> : vector<8xf32>
      %cst_1 = arith.constant dense<true> : vector<8x256xi1>
      %0 = xegpu.load %arg0[%cst], %cst_1 <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
      %1 = vector.multi_reduction <add>, %0, %cst_0 [1] : vector<8x256xf32> to vector<8xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : vector<8xf32>
      gpu.return
    }
    gpu.func @splat_constant() {
      %cst = arith.constant dense<0> : vector<8xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : vector<8xindex>
      gpu.return
    }
    gpu.func @step_broadcast() {
      %0 = vector.step : vector<8xindex>
      %1 = vector.broadcast %0 : vector<8xindex> to vector<256x8xindex>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : vector<256x8xindex>
      gpu.return
    }
    gpu.func @create_nd_tdesc_with_shared_data(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      gpu.return
    }
    gpu.func @broadcast(%arg0: memref<128x1xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<128x1xf32> -> !xegpu.tensor_desc<128x1xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : !xegpu.tensor_desc<128x1xf32> -> vector<128x1xf32>
      %2 = vector.broadcast %1 : vector<128x1xf32> to vector<128x64xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : vector<128x64xf32>
      gpu.return
    }
    gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1 = arith.constant 1 : index
      %c10 = arith.constant 10 : index
      %c0 = arith.constant 0 : index
      %c256 = arith.constant 256 : index
      %c1024 = arith.constant 1024 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      scf.for %arg2 = %c0 to %c1024 step %c256 {
        %2 = xegpu.load_nd %0[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        xegpu.store_nd %2, %1[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      }
      gpu.return
    }
    gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1_i32 = arith.constant 1 : i32
      %c10_i32 = arith.constant 10 : i32
      %c0_i32 = arith.constant 0 : i32
      %c256 = arith.constant 256 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.load_nd %0[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
        %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
        scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
      } do {
      ^bb0(%arg2: vector<256xf32>, %arg3: i32):
        xegpu.store_nd %arg2, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
        %4 = arith.addi %arg3, %c1_i32 : i32
        %5 = xegpu.load_nd %0[%c256] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5, %4 : vector<256xf32>, i32
      }
      xegpu.store_nd %3#0, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (vector<256xf32>) {
        %5 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      } else {
        %5 = xegpu.load_nd %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      }
      xegpu.store_nd %4, %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %2 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
        %5 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      } else {
        %5 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      }
      xegpu.store_nd %2, %4[0]  : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      gpu.return
    }
    gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_distribution"}> ({
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg26: memref<256x128xf32>):
      %88 = "xegpu.create_nd_tdesc"(%arg26) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg25: memref<256x128xf32>):
      %86 = "xegpu.create_nd_tdesc"(%arg25) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %87 = "xegpu.load_nd"(%86) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "load_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg24: memref<256x128xf32>):
      %84 = "xegpu.create_nd_tdesc"(%arg24) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %85 = "xegpu.load_nd"(%84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "xegpu.store_nd"(%85, %84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_nd_with_offset"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg23: memref<256x128xf32>):
      %83 = "xegpu.create_nd_tdesc"(%arg23) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      "xegpu.prefetch_nd"(%83) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf16>, memref<128x256xf16>) -> ()}> ({
    ^bb0(%arg21: memref<256x128xf16>, %arg22: memref<128x256xf16>):
      %78 = "xegpu.create_nd_tdesc"(%arg21) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf16>) -> !xegpu.tensor_desc<256x128xf16>
      %79 = "xegpu.load_nd"(%78) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf16>) -> vector<256x128xf16>
      %80 = "xegpu.create_nd_tdesc"(%arg22) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x256xf16>) -> !xegpu.tensor_desc<128x256xf16>
      %81 = "xegpu.load_nd"(%80) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : (!xegpu.tensor_desc<128x256xf16>) -> vector<128x256xf16>
      %82 = "xegpu.dpas"(%79, %81) <{layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf16>, vector<128x256xf16>) -> vector<256x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x64xf32>) -> ()}> ({
    ^bb0(%arg20: memref<256x64xf32>):
      %73 = "arith.constant"() <{value = dense<1.000000e+00> : vector<256xf32>}> : () -> vector<256xf32>
      %74 = "xegpu.create_nd_tdesc"(%arg20) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x64xf32>) -> !xegpu.tensor_desc<256x64xf32>
      %75 = "xegpu.load_nd"(%74) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : (!xegpu.tensor_desc<256x64xf32>) -> vector<256x64xf32>
      %76 = "vector.multi_reduction"(%75, %73) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<256x64xf32>, vector<256xf32>) -> vector<256xf32>
      %77 = "xegpu.convert_layout"(%76) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : (vector<256xf32>) -> vector<256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_reduce_dim_1"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %71 = "arith.constant"() <{value = dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>}> : () -> vector<32x1xindex>
      %72 = "xegpu.convert_layout"(%71) <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : (vector<32x1xindex>) -> vector<32x1xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "non_splat_constant"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg19: memref<256x128xf32>):
      %67 = "xegpu.create_nd_tdesc"(%arg19) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %68 = "xegpu.load_nd"(%67) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      %69 = "vector.transpose"(%68) <{permutation = array<i64: 1, 0>}> : (vector<256x128xf32>) -> vector<128x256xf32>
      %70 = "xegpu.convert_layout"(%69) <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<128x256xf32>) -> vector<128x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_transpose"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %65 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16, 16>}> : () -> vector<256x128xi1>
      %66 = "xegpu.convert_layout"(%65) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %62 = "arith.constant"() <{value = 16 : index}> : () -> index
      %63 = "vector.create_mask"(%62, %62) : (index, index) -> vector<256x128xi1>
      %64 = "xegpu.convert_layout"(%63) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_create_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = (memref<4096x128xf32>, memref<4096x128xf32>) -> ()}> ({
    ^bb0(%arg17: memref<4096x128xf32>, %arg18: memref<4096x128xf32>):
      %54 = "arith.constant"() <{value = dense<0xFF800000> : vector<256xf32>}> : () -> vector<256xf32>
      %55 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %56 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %57 = "xegpu.load_nd"(%56, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> vector<256x128xf32>
      %58 = "vector.multi_reduction"(%57, %54) <{kind = #vector.kind<maxnumf>, reduction_dims = array<i64: 1>}> : (vector<256x128xf32>, vector<256xf32>) -> vector<256xf32>
      %59 = "vector.shape_cast"(%58) : (vector<256xf32>) -> vector<256x1xf32>
      %60 = "vector.broadcast"(%59) : (vector<256x1xf32>) -> vector<256x128xf32>
      %61 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      "xegpu.store_nd"(%60, %61, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "distribute_shapecast_expandunitdims_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<2048xf32, 1>) -> (), kernel}> ({
    ^bb0(%arg16: memref<2048xf32, 1>):
      %48 = "arith.constant"() <{value = dense<0> : vector<8x256xindex>}> : () -> vector<8x256xindex>
      %49 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8xf32>}> : () -> vector<8xf32>
      %50 = "arith.constant"() <{value = dense<true> : vector<8x256xi1>}> : () -> vector<8x256xi1>
      %51 = "xegpu.load"(%arg16, %48, %50) <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : (memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1>) -> vector<8x256xf32>
      %52 = "vector.multi_reduction"(%51, %49) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<8x256xf32>, vector<8xf32>) -> vector<8xf32>
      %53 = "xegpu.convert_layout"(%52) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : (vector<8xf32>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "reduction_cross_sg_rr"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %46 = "arith.constant"() <{value = dense<0> : vector<8xindex>}> : () -> vector<8xindex>
      %47 = "xegpu.convert_layout"(%46) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : (vector<8xindex>) -> vector<8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "splat_constant"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %43 = "vector.step"() : () -> vector<8xindex>
      %44 = "vector.broadcast"(%43) : (vector<8xindex>) -> vector<256x8xindex>
      %45 = "xegpu.convert_layout"(%44) <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : (vector<256x8xindex>) -> vector<256x8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "step_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg15: memref<256x128xf32>):
      %42 = "xegpu.create_nd_tdesc"(%arg15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc_with_shared_data"} : () -> ()
    "gpu.func"() <{function_type = (memref<128x1xf32>) -> ()}> ({
    ^bb0(%arg14: memref<128x1xf32>):
      %38 = "xegpu.create_nd_tdesc"(%arg14) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x1xf32>) -> !xegpu.tensor_desc<128x1xf32>
      %39 = "xegpu.load_nd"(%38) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<128x1xf32>) -> vector<128x1xf32>
      %40 = "vector.broadcast"(%39) : (vector<128x1xf32>) -> vector<128x64xf32>
      %41 = "xegpu.convert_layout"(%40) <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : (vector<128x64xf32>) -> vector<128x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg11: memref<1024xf32>, %arg12: memref<1024xf32>):
      %30 = "arith.constant"() <{value = 1 : index}> : () -> index
      %31 = "arith.constant"() <{value = 10 : index}> : () -> index
      %32 = "arith.constant"() <{value = 0 : index}> : () -> index
      %33 = "arith.constant"() <{value = 256 : index}> : () -> index
      %34 = "arith.constant"() <{value = 1024 : index}> : () -> index
      %35 = "xegpu.create_nd_tdesc"(%arg11) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %36 = "xegpu.create_nd_tdesc"(%arg12) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      "scf.for"(%32, %34, %33) ({
      ^bb0(%arg13: index):
        %37 = "xegpu.load_nd"(%35, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "xegpu.store_nd"(%37, %36, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_for"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg5: memref<1024xf32>, %arg6: memref<1024xf32>):
      %19 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %20 = "arith.constant"() <{value = 10 : i32}> : () -> i32
      %21 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %22 = "arith.constant"() <{value = 256 : index}> : () -> index
      %23 = "xegpu.create_nd_tdesc"(%arg5) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %24 = "xegpu.load_nd"(%23) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
      %25 = "xegpu.create_nd_tdesc"(%arg6) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %26:2 = "scf.while"(%24, %21) ({
      ^bb0(%arg9: vector<256xf32>, %arg10: i32):
        %29 = "arith.cmpi"(%arg10, %20) <{predicate = 2 : i64}> : (i32, i32) -> i1
        "scf.condition"(%29, %arg9, %arg10) : (i1, vector<256xf32>, i32) -> ()
      }, {
      ^bb0(%arg7: vector<256xf32>, %arg8: i32):
        "xegpu.store_nd"(%arg7, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
        %27 = "arith.addi"(%arg8, %19) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %28 = "xegpu.load_nd"(%23, %22) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "scf.yield"(%28, %27) : (vector<256xf32>, i32) -> ()
      }) : (vector<256xf32>, i32) -> (vector<256xf32>, i32)
      "xegpu.store_nd"(%26#0, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_while_and_condition"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg3: memref<1024xf32>, %arg4: memref<1024xf32>):
      %11 = "arith.constant"() <{value = 10 : index}> : () -> index
      %12 = "gpu.subgroup_id"() : () -> index
      %13 = "xegpu.create_nd_tdesc"(%arg3) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %14 = "xegpu.create_nd_tdesc"(%arg4) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %15 = "arith.cmpi"(%12, %11) <{predicate = 0 : i64}> : (index, index) -> i1
      %16 = "scf.if"(%15) ({
        %18 = "xegpu.load_nd"(%13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%18) : (vector<256xf32>) -> ()
      }, {
        %17 = "xegpu.load_nd"(%14) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%17) : (vector<256xf32>) -> ()
      }) : (i1) -> vector<256xf32>
      "xegpu.store_nd"(%16, %13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg1: memref<1024xf32>, %arg2: memref<1024xf32>):
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "gpu.subgroup_id"() : () -> index
      %5 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %6 = "xegpu.load_nd"(%5) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> vector<256xf32>
      %7 = "arith.cmpi"(%4, %3) <{predicate = 0 : i64}> : (index, index) -> i1
      %8 = "scf.if"(%7) ({
        %10 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%10) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }, {
        %9 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%9) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }) : (i1) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      "xegpu.store_nd"(%6, %8) <{const_offsets = array<i64: 0>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if_tensor_desc"} : () -> ()
    "gpu.func"() <{function_type = (memref<32x64xf32>) -> ()}> ({
    ^bb0(%arg0: memref<32x64xf32>):
      %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<32x64xf32>) -> !xegpu.tensor_desc<32x64xf32>
      %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : (!xegpu.tensor_desc<32x64xf32>) -> vector<32x64xf32>
      %2 = "xegpu.convert_layout"(%1) <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : (vector<32x64xf32>) -> vector<32x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "convert_layout_optimal"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_1 {
            input: r#"gpu.module @test_distribution {
  gpu.func @create_nd_tdesc(%src: memref<256x128xf32>) {
      %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
  }

  gpu.func @load_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    gpu.return
  }

  gpu.func @store_nd_with_offset(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    xegpu.store_nd %load, %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @prefetch_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    xegpu.prefetch_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @dpas(%a: memref<256x128xf16>, %b: memref<128x256xf16>) {
    %tdesc_a = xegpu.create_nd_tdesc %a : memref<256x128xf16>
      -> !xegpu.tensor_desc<256x128xf16>
    %load_a =  xegpu.load_nd %tdesc_a[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf16>
      -> vector<256x128xf16>
    %tdesc_b = xegpu.create_nd_tdesc %b : memref<128x256xf16>
      -> !xegpu.tensor_desc<128x256xf16>
    %load_b =  xegpu.load_nd %tdesc_b[0, 0] {layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}
      : !xegpu.tensor_desc<128x256xf16>
      -> vector<128x256xf16>
    %dpas = xegpu.dpas %load_a, %load_b
       {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>,
        layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>,
        layout_cd =  #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
    gpu.return
  }

  gpu.func @vector_reduce_dim_1(%src: memref<256x64xf32>) {
    %cst = arith.constant dense<1.0> : vector<256xf32>
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x64xf32>
      -> !xegpu.tensor_desc<256x64xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}
      : !xegpu.tensor_desc<256x64xf32>
      -> vector<256x64xf32>
    %reduce = vector.multi_reduction <add>, %load, %cst [1]
      : vector<256x64xf32> to vector<256xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>
      }> : vector<256xf32>
    gpu.return
  }

  gpu.func @non_splat_constant() {
    %cst_2 = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>,
        target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>
      }> : vector<32x1xindex>    
    gpu.return
  }

  gpu.func @vector_transpose(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order =[0, 1]>}
        : !xegpu.tensor_desc<256x128xf32>
        -> vector<256x128xf32>
    %trans = vector.transpose %load, [1, 0]
    : vector<256x128xf32> to vector<128x256xf32>
    %anchor = xegpu.convert_layout %trans
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>
      }> : vector<128x256xf32>
      gpu.return
  }

  gpu.func @vector_mask_2D() {
    %constant_mask = vector.constant_mask [16, 16] : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @vector_create_mask_2D() {
    %cst16 = arith.constant 16 : index
    %constant_mask = vector.create_mask %cst16, %cst16 : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
    %cst_0 = arith.constant dense<0xFF800000> : vector<256xf32>
    %block_id_x = gpu.block_id x
    %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    %1 = xegpu.load_nd %0[%block_id_x, 0] {layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}  : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
    %2 = vector.multi_reduction <minimumf>, %1, %cst_0 [1] : vector<256x128xf32> to vector<256xf32>
    %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
    %4 = vector.broadcast %3 : vector<256x1xf32>to vector<256x128xf32>
    %9 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    xegpu.store_nd %4, %9[%block_id_x, 0] <{layout =#xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}>: vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    gpu.return
  }

  gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
    //
    //
    // Local reductions
    //
    // Shape cast for SLM store
    //
    // SLM allocation and mem_desc
    //
    // Store to SLM
    //
    // Load from SLM
    //
    // Final reduction

    %offset = arith.constant dense<0> : vector<8x256xindex>
    %acc = arith.constant dense<0.000000e+00> : vector<8xf32>
    %mask = arith.constant dense<true> : vector<8x256xi1>
    %val = xegpu.load %arg0[%offset], %mask <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
    %reduce = vector.multi_reduction <add>, %val, %acc [1] : vector<8x256xf32> to vector<8xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>
      }> : vector<8xf32>
    gpu.return
  }

  gpu.func @splat_constant() {
    %cst_2 = arith.constant dense<0> : vector<8xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>,
        target_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>
      }> : vector<8xindex>
    gpu.return
  }

  gpu.func @step_broadcast() {
    %2 = vector.step : vector<8xindex>
    %bcast = vector.broadcast %2 : vector<8xindex> to vector<256x8xindex>
    %anchor = xegpu.convert_layout %bcast
      <{
        input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>,
        target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>
      }> : vector<256x8xindex>
    gpu.return
  }

  gpu.func @create_nd_tdesc_with_shared_data(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
    gpu.return
  }

  gpu.func @broadcast(%src: memref<128x1xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<128x1xf32>
      -> !xegpu.tensor_desc<128x1xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout =  #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<128x1xf32>
      -> vector<128x1xf32>
    %broadcast = vector.broadcast %load
      : vector<128x1xf32> to vector<128x64xf32>
    %anchor = xegpu.convert_layout %broadcast
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>
      }> : vector<128x64xf32>
    gpu.return
  }

  gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %c0 = arith.constant 0 : index
    %c256 = arith.constant 256 : index
    %c1024 = arith.constant 1024 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    scf.for %arg2 = %c0 to %c1024 step %c256 {
      %3 = xegpu.load_nd %0[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      xegpu.store_nd %3, %1[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    }
    gpu.return
  }

  gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1_i32 = arith.constant 1 : i32
    %c10_i32 = arith.constant 10 : i32
    %c0_i32 = arith.constant 0 : i32
    %c256 = arith.constant 256 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.load_nd %0[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
      %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
      scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
    } do {
    ^bb0(%arg2: vector<256xf32>, %arg3: i32):
      xegpu.store_nd %arg2, %2[0] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      %4 = arith.addi %arg3, %c1_i32 : i32
      %6 = xegpu.load_nd %0[%c256] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %6, %4 : vector<256xf32>, i32
    }
    xegpu.store_nd %3#0, %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %0 = gpu.subgroup_id : index
    %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3 = arith.cmpi eq, %0, %c10 : index
    %4 = scf.if %3 -> (vector<256xf32>) {
      %5 = xegpu.load_nd %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    } else {
      %5 = xegpu.load_nd %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    }
    xegpu.store_nd %4, %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %id = gpu.subgroup_id : index

    %t = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    %d = xegpu.load_nd %t[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}: !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>

    %0 = arith.cmpi eq, %id, %c10 : index
    %1 = scf.if %0 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
      %2 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %2 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    } else {
      %3 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %3 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    }
    xegpu.store_nd %d, %1[0] : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    gpu.return
  }

  gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
    %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
    %1 = xegpu.load_nd %0[0, 0] {layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>} : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
    %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>,
                                   target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
    gpu.return
  }

}
"#,
            custom: r#"module {
  gpu.module @test_distribution {
    gpu.func @create_nd_tdesc(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
    }
    gpu.func @load_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      gpu.return
    }
    gpu.func @store_nd_with_offset(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      xegpu.store_nd %1, %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @prefetch_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      xegpu.prefetch_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @dpas(%arg0: memref<256x128xf16>, %arg1: memref<128x256xf16>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf16> -> !xegpu.tensor_desc<256x128xf16>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf16> -> vector<256x128xf16>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<128x256xf16> -> !xegpu.tensor_desc<128x256xf16>
      %3 = xegpu.load_nd %2[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : !xegpu.tensor_desc<128x256xf16> -> vector<128x256xf16>
      %4 = xegpu.dpas %1, %3 {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>} : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
      gpu.return
    }
    gpu.func @vector_reduce_dim_1(%arg0: memref<256x64xf32>) {
      %cst = arith.constant dense<1.000000e+00> : vector<256xf32>
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x64xf32> -> !xegpu.tensor_desc<256x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : !xegpu.tensor_desc<256x64xf32> -> vector<256x64xf32>
      %2 = vector.multi_reduction <add>, %1, %cst [1] : vector<256x64xf32> to vector<256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : vector<256xf32>
      gpu.return
    }
    gpu.func @non_splat_constant() {
      %cst = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : vector<32x1xindex>
      gpu.return
    }
    gpu.func @vector_transpose(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      %2 = vector.transpose %1, [1, 0] : vector<256x128xf32> to vector<128x256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<128x256xf32>
      gpu.return
    }
    gpu.func @vector_mask_2D() {
      %0 = vector.constant_mask [16, 16] : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @vector_create_mask_2D() {
      %c16 = arith.constant 16 : index
      %0 = vector.create_mask %c16, %c16 : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
      %cst = arith.constant dense<0xFF800000> : vector<256xf32>
      %block_id_x = gpu.block_id x
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %1 = xegpu.load_nd %0[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
      %2 = vector.multi_reduction <minimumf>, %1, %cst [1] : vector<256x128xf32> to vector<256xf32>
      %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
      %4 = vector.broadcast %3 : vector<256x1xf32> to vector<256x128xf32>
      %5 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      xegpu.store_nd %4, %5[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      gpu.return
    }
    gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
      %cst = arith.constant dense<0> : vector<8x256xindex>
      %cst_0 = arith.constant dense<0.000000e+00> : vector<8xf32>
      %cst_1 = arith.constant dense<true> : vector<8x256xi1>
      %0 = xegpu.load %arg0[%cst], %cst_1 <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
      %1 = vector.multi_reduction <add>, %0, %cst_0 [1] : vector<8x256xf32> to vector<8xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : vector<8xf32>
      gpu.return
    }
    gpu.func @splat_constant() {
      %cst = arith.constant dense<0> : vector<8xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : vector<8xindex>
      gpu.return
    }
    gpu.func @step_broadcast() {
      %0 = vector.step : vector<8xindex>
      %1 = vector.broadcast %0 : vector<8xindex> to vector<256x8xindex>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : vector<256x8xindex>
      gpu.return
    }
    gpu.func @create_nd_tdesc_with_shared_data(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      gpu.return
    }
    gpu.func @broadcast(%arg0: memref<128x1xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<128x1xf32> -> !xegpu.tensor_desc<128x1xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : !xegpu.tensor_desc<128x1xf32> -> vector<128x1xf32>
      %2 = vector.broadcast %1 : vector<128x1xf32> to vector<128x64xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : vector<128x64xf32>
      gpu.return
    }
    gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1 = arith.constant 1 : index
      %c10 = arith.constant 10 : index
      %c0 = arith.constant 0 : index
      %c256 = arith.constant 256 : index
      %c1024 = arith.constant 1024 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      scf.for %arg2 = %c0 to %c1024 step %c256 {
        %2 = xegpu.load_nd %0[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        xegpu.store_nd %2, %1[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      }
      gpu.return
    }
    gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1_i32 = arith.constant 1 : i32
      %c10_i32 = arith.constant 10 : i32
      %c0_i32 = arith.constant 0 : i32
      %c256 = arith.constant 256 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.load_nd %0[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
        %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
        scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
      } do {
      ^bb0(%arg2: vector<256xf32>, %arg3: i32):
        xegpu.store_nd %arg2, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
        %4 = arith.addi %arg3, %c1_i32 : i32
        %5 = xegpu.load_nd %0[%c256] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5, %4 : vector<256xf32>, i32
      }
      xegpu.store_nd %3#0, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (vector<256xf32>) {
        %5 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      } else {
        %5 = xegpu.load_nd %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      }
      xegpu.store_nd %4, %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %2 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
        %5 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      } else {
        %5 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      }
      xegpu.store_nd %2, %4[0]  : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      gpu.return
    }
    gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_distribution"}> ({
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg26: memref<256x128xf32>):
      %88 = "xegpu.create_nd_tdesc"(%arg26) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg25: memref<256x128xf32>):
      %86 = "xegpu.create_nd_tdesc"(%arg25) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %87 = "xegpu.load_nd"(%86) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "load_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg24: memref<256x128xf32>):
      %84 = "xegpu.create_nd_tdesc"(%arg24) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %85 = "xegpu.load_nd"(%84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "xegpu.store_nd"(%85, %84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_nd_with_offset"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg23: memref<256x128xf32>):
      %83 = "xegpu.create_nd_tdesc"(%arg23) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      "xegpu.prefetch_nd"(%83) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf16>, memref<128x256xf16>) -> ()}> ({
    ^bb0(%arg21: memref<256x128xf16>, %arg22: memref<128x256xf16>):
      %78 = "xegpu.create_nd_tdesc"(%arg21) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf16>) -> !xegpu.tensor_desc<256x128xf16>
      %79 = "xegpu.load_nd"(%78) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf16>) -> vector<256x128xf16>
      %80 = "xegpu.create_nd_tdesc"(%arg22) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x256xf16>) -> !xegpu.tensor_desc<128x256xf16>
      %81 = "xegpu.load_nd"(%80) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : (!xegpu.tensor_desc<128x256xf16>) -> vector<128x256xf16>
      %82 = "xegpu.dpas"(%79, %81) <{layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf16>, vector<128x256xf16>) -> vector<256x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x64xf32>) -> ()}> ({
    ^bb0(%arg20: memref<256x64xf32>):
      %73 = "arith.constant"() <{value = dense<1.000000e+00> : vector<256xf32>}> : () -> vector<256xf32>
      %74 = "xegpu.create_nd_tdesc"(%arg20) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x64xf32>) -> !xegpu.tensor_desc<256x64xf32>
      %75 = "xegpu.load_nd"(%74) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : (!xegpu.tensor_desc<256x64xf32>) -> vector<256x64xf32>
      %76 = "vector.multi_reduction"(%75, %73) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<256x64xf32>, vector<256xf32>) -> vector<256xf32>
      %77 = "xegpu.convert_layout"(%76) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : (vector<256xf32>) -> vector<256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_reduce_dim_1"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %71 = "arith.constant"() <{value = dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>}> : () -> vector<32x1xindex>
      %72 = "xegpu.convert_layout"(%71) <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : (vector<32x1xindex>) -> vector<32x1xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "non_splat_constant"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg19: memref<256x128xf32>):
      %67 = "xegpu.create_nd_tdesc"(%arg19) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %68 = "xegpu.load_nd"(%67) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      %69 = "vector.transpose"(%68) <{permutation = array<i64: 1, 0>}> : (vector<256x128xf32>) -> vector<128x256xf32>
      %70 = "xegpu.convert_layout"(%69) <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<128x256xf32>) -> vector<128x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_transpose"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %65 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16, 16>}> : () -> vector<256x128xi1>
      %66 = "xegpu.convert_layout"(%65) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %62 = "arith.constant"() <{value = 16 : index}> : () -> index
      %63 = "vector.create_mask"(%62, %62) : (index, index) -> vector<256x128xi1>
      %64 = "xegpu.convert_layout"(%63) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_create_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = (memref<4096x128xf32>, memref<4096x128xf32>) -> ()}> ({
    ^bb0(%arg17: memref<4096x128xf32>, %arg18: memref<4096x128xf32>):
      %54 = "arith.constant"() <{value = dense<0xFF800000> : vector<256xf32>}> : () -> vector<256xf32>
      %55 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %56 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %57 = "xegpu.load_nd"(%56, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> vector<256x128xf32>
      %58 = "vector.multi_reduction"(%57, %54) <{kind = #vector.kind<minimumf>, reduction_dims = array<i64: 1>}> : (vector<256x128xf32>, vector<256xf32>) -> vector<256xf32>
      %59 = "vector.shape_cast"(%58) : (vector<256xf32>) -> vector<256x1xf32>
      %60 = "vector.broadcast"(%59) : (vector<256x1xf32>) -> vector<256x128xf32>
      %61 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      "xegpu.store_nd"(%60, %61, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "distribute_shapecast_expandunitdims_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<2048xf32, 1>) -> (), kernel}> ({
    ^bb0(%arg16: memref<2048xf32, 1>):
      %48 = "arith.constant"() <{value = dense<0> : vector<8x256xindex>}> : () -> vector<8x256xindex>
      %49 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8xf32>}> : () -> vector<8xf32>
      %50 = "arith.constant"() <{value = dense<true> : vector<8x256xi1>}> : () -> vector<8x256xi1>
      %51 = "xegpu.load"(%arg16, %48, %50) <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : (memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1>) -> vector<8x256xf32>
      %52 = "vector.multi_reduction"(%51, %49) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<8x256xf32>, vector<8xf32>) -> vector<8xf32>
      %53 = "xegpu.convert_layout"(%52) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : (vector<8xf32>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "reduction_cross_sg_rr"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %46 = "arith.constant"() <{value = dense<0> : vector<8xindex>}> : () -> vector<8xindex>
      %47 = "xegpu.convert_layout"(%46) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : (vector<8xindex>) -> vector<8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "splat_constant"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %43 = "vector.step"() : () -> vector<8xindex>
      %44 = "vector.broadcast"(%43) : (vector<8xindex>) -> vector<256x8xindex>
      %45 = "xegpu.convert_layout"(%44) <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : (vector<256x8xindex>) -> vector<256x8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "step_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg15: memref<256x128xf32>):
      %42 = "xegpu.create_nd_tdesc"(%arg15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc_with_shared_data"} : () -> ()
    "gpu.func"() <{function_type = (memref<128x1xf32>) -> ()}> ({
    ^bb0(%arg14: memref<128x1xf32>):
      %38 = "xegpu.create_nd_tdesc"(%arg14) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x1xf32>) -> !xegpu.tensor_desc<128x1xf32>
      %39 = "xegpu.load_nd"(%38) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<128x1xf32>) -> vector<128x1xf32>
      %40 = "vector.broadcast"(%39) : (vector<128x1xf32>) -> vector<128x64xf32>
      %41 = "xegpu.convert_layout"(%40) <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : (vector<128x64xf32>) -> vector<128x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg11: memref<1024xf32>, %arg12: memref<1024xf32>):
      %30 = "arith.constant"() <{value = 1 : index}> : () -> index
      %31 = "arith.constant"() <{value = 10 : index}> : () -> index
      %32 = "arith.constant"() <{value = 0 : index}> : () -> index
      %33 = "arith.constant"() <{value = 256 : index}> : () -> index
      %34 = "arith.constant"() <{value = 1024 : index}> : () -> index
      %35 = "xegpu.create_nd_tdesc"(%arg11) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %36 = "xegpu.create_nd_tdesc"(%arg12) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      "scf.for"(%32, %34, %33) ({
      ^bb0(%arg13: index):
        %37 = "xegpu.load_nd"(%35, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "xegpu.store_nd"(%37, %36, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_for"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg5: memref<1024xf32>, %arg6: memref<1024xf32>):
      %19 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %20 = "arith.constant"() <{value = 10 : i32}> : () -> i32
      %21 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %22 = "arith.constant"() <{value = 256 : index}> : () -> index
      %23 = "xegpu.create_nd_tdesc"(%arg5) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %24 = "xegpu.load_nd"(%23) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
      %25 = "xegpu.create_nd_tdesc"(%arg6) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %26:2 = "scf.while"(%24, %21) ({
      ^bb0(%arg9: vector<256xf32>, %arg10: i32):
        %29 = "arith.cmpi"(%arg10, %20) <{predicate = 2 : i64}> : (i32, i32) -> i1
        "scf.condition"(%29, %arg9, %arg10) : (i1, vector<256xf32>, i32) -> ()
      }, {
      ^bb0(%arg7: vector<256xf32>, %arg8: i32):
        "xegpu.store_nd"(%arg7, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
        %27 = "arith.addi"(%arg8, %19) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %28 = "xegpu.load_nd"(%23, %22) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "scf.yield"(%28, %27) : (vector<256xf32>, i32) -> ()
      }) : (vector<256xf32>, i32) -> (vector<256xf32>, i32)
      "xegpu.store_nd"(%26#0, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_while_and_condition"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg3: memref<1024xf32>, %arg4: memref<1024xf32>):
      %11 = "arith.constant"() <{value = 10 : index}> : () -> index
      %12 = "gpu.subgroup_id"() : () -> index
      %13 = "xegpu.create_nd_tdesc"(%arg3) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %14 = "xegpu.create_nd_tdesc"(%arg4) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %15 = "arith.cmpi"(%12, %11) <{predicate = 0 : i64}> : (index, index) -> i1
      %16 = "scf.if"(%15) ({
        %18 = "xegpu.load_nd"(%13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%18) : (vector<256xf32>) -> ()
      }, {
        %17 = "xegpu.load_nd"(%14) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%17) : (vector<256xf32>) -> ()
      }) : (i1) -> vector<256xf32>
      "xegpu.store_nd"(%16, %13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg1: memref<1024xf32>, %arg2: memref<1024xf32>):
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "gpu.subgroup_id"() : () -> index
      %5 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %6 = "xegpu.load_nd"(%5) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> vector<256xf32>
      %7 = "arith.cmpi"(%4, %3) <{predicate = 0 : i64}> : (index, index) -> i1
      %8 = "scf.if"(%7) ({
        %10 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%10) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }, {
        %9 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%9) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }) : (i1) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      "xegpu.store_nd"(%6, %8) <{const_offsets = array<i64: 0>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if_tensor_desc"} : () -> ()
    "gpu.func"() <{function_type = (memref<32x64xf32>) -> ()}> ({
    ^bb0(%arg0: memref<32x64xf32>):
      %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<32x64xf32>) -> !xegpu.tensor_desc<32x64xf32>
      %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : (!xegpu.tensor_desc<32x64xf32>) -> vector<32x64xf32>
      %2 = "xegpu.convert_layout"(%1) <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : (vector<32x64xf32>) -> vector<32x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "convert_layout_optimal"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_2 {
            input: r#"gpu.module @test_distribution {
  gpu.func @create_nd_tdesc(%src: memref<256x128xf32>) {
      %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
  }

  gpu.func @load_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    gpu.return
  }

  gpu.func @store_nd_with_offset(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src: memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
      -> vector<256x128xf32>
    xegpu.store_nd %load, %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @prefetch_nd(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<256x128xf32>
    xegpu.prefetch_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf32>
    gpu.return
  }

  gpu.func @dpas(%a: memref<256x128xf16>, %b: memref<128x256xf16>) {
    %tdesc_a = xegpu.create_nd_tdesc %a : memref<256x128xf16>
      -> !xegpu.tensor_desc<256x128xf16>
    %load_a =  xegpu.load_nd %tdesc_a[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<256x128xf16>
      -> vector<256x128xf16>
    %tdesc_b = xegpu.create_nd_tdesc %b : memref<128x256xf16>
      -> !xegpu.tensor_desc<128x256xf16>
    %load_b =  xegpu.load_nd %tdesc_b[0, 0] {layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}
      : !xegpu.tensor_desc<128x256xf16>
      -> vector<128x256xf16>
    %dpas = xegpu.dpas %load_a, %load_b
       {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>,
        layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>,
        layout_cd =  #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}
      : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
    gpu.return
  }

  gpu.func @vector_reduce_dim_1(%src: memref<256x64xf32>) {
    %cst = arith.constant dense<1.0> : vector<256xf32>
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x64xf32>
      -> !xegpu.tensor_desc<256x64xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}
      : !xegpu.tensor_desc<256x64xf32>
      -> vector<256x64xf32>
    %reduce = vector.multi_reduction <add>, %load, %cst [1]
      : vector<256x64xf32> to vector<256xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>
      }> : vector<256xf32>
    gpu.return
  }

  gpu.func @non_splat_constant() {
    %cst_2 = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>,
        target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>
      }> : vector<32x1xindex>    
    gpu.return
  }

  gpu.func @vector_transpose(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
        -> !xegpu.tensor_desc<256x128xf32>
    %load = xegpu.load_nd %tdesc[0, 0] {layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order =[0, 1]>}
        : !xegpu.tensor_desc<256x128xf32>
        -> vector<256x128xf32>
    %trans = vector.transpose %load, [1, 0]
    : vector<256x128xf32> to vector<128x256xf32>
    %anchor = xegpu.convert_layout %trans
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>
      }> : vector<128x256xf32>
      gpu.return
  }

  gpu.func @vector_mask_2D() {
    %constant_mask = vector.constant_mask [16, 16] : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @vector_create_mask_2D() {
    %cst16 = arith.constant 16 : index
    %constant_mask = vector.create_mask %cst16, %cst16 : vector<256x128xi1>
    %anchor = xegpu.convert_layout %constant_mask
      <{
        input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>,
        target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>
      }> : vector<256x128xi1>
    gpu.return
  }

  gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
    %cst_0 = arith.constant dense<0xFF800000> : vector<256xf32>
    %block_id_x = gpu.block_id x
    %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    %1 = xegpu.load_nd %0[%block_id_x, 0] {layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}  : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
    %2 = vector.multi_reduction <minnumf>, %1, %cst_0 [1] : vector<256x128xf32> to vector<256xf32>
    %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
    %4 = vector.broadcast %3 : vector<256x1xf32>to vector<256x128xf32>
    %9 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    xegpu.store_nd %4, %9[%block_id_x, 0] <{layout =#xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}>: vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
    gpu.return
  }

  gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
    //
    //
    // Local reductions
    //
    // Shape cast for SLM store
    //
    // SLM allocation and mem_desc
    //
    // Store to SLM
    //
    // Load from SLM
    //
    // Final reduction

    %offset = arith.constant dense<0> : vector<8x256xindex>
    %acc = arith.constant dense<0.000000e+00> : vector<8xf32>
    %mask = arith.constant dense<true> : vector<8x256xi1>
    %val = xegpu.load %arg0[%offset], %mask <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
    %reduce = vector.multi_reduction <add>, %val, %acc [1] : vector<8x256xf32> to vector<8xf32>
    %anchor = xegpu.convert_layout %reduce
      <{
        input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>,
        target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>
      }> : vector<8xf32>
    gpu.return
  }

  gpu.func @splat_constant() {
    %cst_2 = arith.constant dense<0> : vector<8xindex>
    %anchor = xegpu.convert_layout %cst_2
      <{
        input_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>,
        target_layout =  #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>
      }> : vector<8xindex>
    gpu.return
  }

  gpu.func @step_broadcast() {
    %2 = vector.step : vector<8xindex>
    %bcast = vector.broadcast %2 : vector<8xindex> to vector<256x8xindex>
    %anchor = xegpu.convert_layout %bcast
      <{
        input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>,
        target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>
      }> : vector<256x8xindex>
    gpu.return
  }

  gpu.func @create_nd_tdesc_with_shared_data(%src: memref<256x128xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<256x128xf32>
      -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
    gpu.return
  }

  gpu.func @broadcast(%src: memref<128x1xf32>) {
    %tdesc = xegpu.create_nd_tdesc %src : memref<128x1xf32>
      -> !xegpu.tensor_desc<128x1xf32>
    %load =  xegpu.load_nd %tdesc[0, 0] {layout =  #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}
      : !xegpu.tensor_desc<128x1xf32>
      -> vector<128x1xf32>
    %broadcast = vector.broadcast %load
      : vector<128x1xf32> to vector<128x64xf32>
    %anchor = xegpu.convert_layout %broadcast
      <{
        input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>,
        target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>
      }> : vector<128x64xf32>
    gpu.return
  }

  gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1 = arith.constant 1 : index
    %c10 = arith.constant 10 : index
    %c0 = arith.constant 0 : index
    %c256 = arith.constant 256 : index
    %c1024 = arith.constant 1024 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    scf.for %arg2 = %c0 to %c1024 step %c256 {
      %3 = xegpu.load_nd %0[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      xegpu.store_nd %3, %1[%arg2] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    }
    gpu.return
  }

  gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c1_i32 = arith.constant 1 : i32
    %c10_i32 = arith.constant 10 : i32
    %c0_i32 = arith.constant 0 : i32
    %c256 = arith.constant 256 : index
    %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %1 = xegpu.load_nd %0[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
      %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
      scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
    } do {
    ^bb0(%arg2: vector<256xf32>, %arg3: i32):
      xegpu.store_nd %arg2, %2[0] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      %4 = arith.addi %arg3, %c1_i32 : i32
      %6 = xegpu.load_nd %0[%c256] {layout =  #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %6, %4 : vector<256xf32>, i32
    }
    xegpu.store_nd %3#0, %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %0 = gpu.subgroup_id : index
    %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
    %3 = arith.cmpi eq, %0, %c10 : index
    %4 = scf.if %3 -> (vector<256xf32>) {
      %5 = xegpu.load_nd %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    } else {
      %5 = xegpu.load_nd %2[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      scf.yield %5 : vector<256xf32>
    }
    xegpu.store_nd %4, %1[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>} : vector<256xf32>, !xegpu.tensor_desc<256xf32>
    gpu.return
  }

  gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
    %c10 = arith.constant 10 : index
    %id = gpu.subgroup_id : index

    %t = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    %d = xegpu.load_nd %t[0] {layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}: !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>

    %0 = arith.cmpi eq, %id, %c10 : index
    %1 = scf.if %0 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
      %2 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %2 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    } else {
      %3 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      scf.yield %3 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    }
    xegpu.store_nd %d, %1[0] : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
    gpu.return
  }

  gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
    %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
    %1 = xegpu.load_nd %0[0, 0] {layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>} : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
    %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>,
                                   target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
    gpu.return
  }

}
"#,
            custom: r#"module {
  gpu.module @test_distribution {
    gpu.func @create_nd_tdesc(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      gpu.return
    }
    gpu.func @load_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      gpu.return
    }
    gpu.func @store_nd_with_offset(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      xegpu.store_nd %1, %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @prefetch_nd(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      xegpu.prefetch_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf32>
      gpu.return
    }
    gpu.func @dpas(%arg0: memref<256x128xf16>, %arg1: memref<128x256xf16>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf16> -> !xegpu.tensor_desc<256x128xf16>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : !xegpu.tensor_desc<256x128xf16> -> vector<256x128xf16>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<128x256xf16> -> !xegpu.tensor_desc<128x256xf16>
      %3 = xegpu.load_nd %2[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : !xegpu.tensor_desc<128x256xf16> -> vector<128x256xf16>
      %4 = xegpu.dpas %1, %3 {layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>} : vector<256x128xf16>, vector<128x256xf16> -> vector<256x256xf32>
      gpu.return
    }
    gpu.func @vector_reduce_dim_1(%arg0: memref<256x64xf32>) {
      %cst = arith.constant dense<1.000000e+00> : vector<256xf32>
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x64xf32> -> !xegpu.tensor_desc<256x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : !xegpu.tensor_desc<256x64xf32> -> vector<256x64xf32>
      %2 = vector.multi_reduction <add>, %1, %cst [1] : vector<256x64xf32> to vector<256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : vector<256xf32>
      gpu.return
    }
    gpu.func @non_splat_constant() {
      %cst = arith.constant dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : vector<32x1xindex>
      gpu.return
    }
    gpu.func @vector_transpose(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<256x128xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : !xegpu.tensor_desc<256x128xf32> -> vector<256x128xf32>
      %2 = vector.transpose %1, [1, 0] : vector<256x128xf32> to vector<128x256xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<128x256xf32>
      gpu.return
    }
    gpu.func @vector_mask_2D() {
      %0 = vector.constant_mask [16, 16] : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @vector_create_mask_2D() {
      %c16 = arith.constant 16 : index
      %0 = vector.create_mask %c16, %c16 : vector<256x128xi1>
      %1 = xegpu.convert_layout %0 <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : vector<256x128xi1>
      gpu.return
    }
    gpu.func @distribute_shapecast_expandunitdims_broadcast(%arg0: memref<4096x128xf32>, %arg1: memref<4096x128xf32>) {
      %cst = arith.constant dense<0xFF800000> : vector<256xf32>
      %block_id_x = gpu.block_id x
      %0 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %1 = xegpu.load_nd %0[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>> -> vector<256x128xf32>
      %2 = vector.multi_reduction <minnumf>, %1, %cst [1] : vector<256x128xf32> to vector<256xf32>
      %3 = vector.shape_cast %2 : vector<256xf32> to vector<256x1xf32>
      %4 = vector.broadcast %3 : vector<256x1xf32> to vector<256x128xf32>
      %5 = xegpu.create_nd_tdesc %arg0 : memref<4096x128xf32> -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      xegpu.store_nd %4, %5[%block_id_x, 0] <{layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      gpu.return
    }
    gpu.func @reduction_cross_sg_rr(%arg0: memref<2048xf32, 1>) kernel {
      %cst = arith.constant dense<0> : vector<8x256xindex>
      %cst_0 = arith.constant dense<0.000000e+00> : vector<8xf32>
      %cst_1 = arith.constant dense<true> : vector<8x256xi1>
      %0 = xegpu.load %arg0[%cst], %cst_1 <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1> -> vector<8x256xf32>
      %1 = vector.multi_reduction <add>, %0, %cst_0 [1] : vector<8x256xf32> to vector<8xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : vector<8xf32>
      gpu.return
    }
    gpu.func @splat_constant() {
      %cst = arith.constant dense<0> : vector<8xindex>
      %0 = xegpu.convert_layout %cst <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : vector<8xindex>
      gpu.return
    }
    gpu.func @step_broadcast() {
      %0 = vector.step : vector<8xindex>
      %1 = vector.broadcast %0 : vector<8xindex> to vector<256x8xindex>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : vector<256x8xindex>
      gpu.return
    }
    gpu.func @create_nd_tdesc_with_shared_data(%arg0: memref<256x128xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<256x128xf32> -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      gpu.return
    }
    gpu.func @broadcast(%arg0: memref<128x1xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<128x1xf32> -> !xegpu.tensor_desc<128x1xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : !xegpu.tensor_desc<128x1xf32> -> vector<128x1xf32>
      %2 = vector.broadcast %1 : vector<128x1xf32> to vector<128x64xf32>
      %3 = xegpu.convert_layout %2 <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : vector<128x64xf32>
      gpu.return
    }
    gpu.func @scf_for(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1 = arith.constant 1 : index
      %c10 = arith.constant 10 : index
      %c0 = arith.constant 0 : index
      %c256 = arith.constant 256 : index
      %c1024 = arith.constant 1024 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      scf.for %arg2 = %c0 to %c1024 step %c256 {
        %2 = xegpu.load_nd %0[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        xegpu.store_nd %2, %1[%arg2] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      }
      gpu.return
    }
    gpu.func @scf_while_and_condition(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c1_i32 = arith.constant 1 : i32
      %c10_i32 = arith.constant 10 : i32
      %c0_i32 = arith.constant 0 : i32
      %c256 = arith.constant 256 : index
      %0 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %1 = xegpu.load_nd %0[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3:2 = scf.while (%arg2 = %1, %arg3 = %c0_i32) : (vector<256xf32>, i32) -> (vector<256xf32>, i32) {
        %4 = arith.cmpi slt, %arg3, %c10_i32 : i32
        scf.condition(%4) %arg2, %arg3 : vector<256xf32>, i32
      } do {
      ^bb0(%arg2: vector<256xf32>, %arg3: i32):
        xegpu.store_nd %arg2, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
        %4 = arith.addi %arg3, %c1_i32 : i32
        %5 = xegpu.load_nd %0[%c256] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5, %4 : vector<256xf32>, i32
      }
      xegpu.store_nd %3#0, %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %2 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (vector<256xf32>) {
        %5 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      } else {
        %5 = xegpu.load_nd %2[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32> -> vector<256xf32>
        scf.yield %5 : vector<256xf32>
      }
      xegpu.store_nd %4, %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : vector<256xf32>, !xegpu.tensor_desc<256xf32>
      gpu.return
    }
    gpu.func @scf_if_tensor_desc(%arg0: memref<1024xf32>, %arg1: memref<1024xf32>) {
      %c10 = arith.constant 10 : index
      %0 = gpu.subgroup_id : index
      %1 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %2 = xegpu.load_nd %1[0] <{layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>> -> vector<256xf32>
      %3 = arith.cmpi eq, %0, %c10 : index
      %4 = scf.if %3 -> (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) {
        %5 = xegpu.create_nd_tdesc %arg0 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      } else {
        %5 = xegpu.create_nd_tdesc %arg1 : memref<1024xf32> -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        scf.yield %5 : !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      }
      xegpu.store_nd %2, %4[0]  : vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      gpu.return
    }
    gpu.func @convert_layout_optimal(%arg0: memref<32x64xf32>) {
      %0 = xegpu.create_nd_tdesc %arg0 : memref<32x64xf32> -> !xegpu.tensor_desc<32x64xf32>
      %1 = xegpu.load_nd %0[0, 0] <{layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : !xegpu.tensor_desc<32x64xf32> -> vector<32x64xf32>
      %2 = xegpu.convert_layout %1 <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : vector<32x64xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_distribution"}> ({
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg26: memref<256x128xf32>):
      %88 = "xegpu.create_nd_tdesc"(%arg26) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg25: memref<256x128xf32>):
      %86 = "xegpu.create_nd_tdesc"(%arg25) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %87 = "xegpu.load_nd"(%86) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "load_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg24: memref<256x128xf32>):
      %84 = "xegpu.create_nd_tdesc"(%arg24) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %85 = "xegpu.load_nd"(%84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      "xegpu.store_nd"(%85, %84) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "store_nd_with_offset"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg23: memref<256x128xf32>):
      %83 = "xegpu.create_nd_tdesc"(%arg23) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      "xegpu.prefetch_nd"(%83) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "prefetch_nd"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf16>, memref<128x256xf16>) -> ()}> ({
    ^bb0(%arg21: memref<256x128xf16>, %arg22: memref<128x256xf16>):
      %78 = "xegpu.create_nd_tdesc"(%arg21) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf16>) -> !xegpu.tensor_desc<256x128xf16>
      %79 = "xegpu.load_nd"(%78) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<256x128xf16>) -> vector<256x128xf16>
      %80 = "xegpu.create_nd_tdesc"(%arg22) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x256xf16>) -> !xegpu.tensor_desc<128x256xf16>
      %81 = "xegpu.load_nd"(%80) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>}> : (!xegpu.tensor_desc<128x256xf16>) -> vector<128x256xf16>
      %82 = "xegpu.dpas"(%79, %81) <{layout_a = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>, layout_b = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [2, 1]>, layout_cd = #xegpu.layout<sg_layout = [8, 8], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<256x128xf16>, vector<128x256xf16>) -> vector<256x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "dpas"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x64xf32>) -> ()}> ({
    ^bb0(%arg20: memref<256x64xf32>):
      %73 = "arith.constant"() <{value = dense<1.000000e+00> : vector<256xf32>}> : () -> vector<256xf32>
      %74 = "xegpu.create_nd_tdesc"(%arg20) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x64xf32>) -> !xegpu.tensor_desc<256x64xf32>
      %75 = "xegpu.load_nd"(%74) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>}> : (!xegpu.tensor_desc<256x64xf32>) -> vector<256x64xf32>
      %76 = "vector.multi_reduction"(%75, %73) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<256x64xf32>, vector<256xf32>) -> vector<256xf32>
      %77 = "xegpu.convert_layout"(%76) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [8, 1], sg_data = [16, 64]>, dims = [1]>}> : (vector<256xf32>) -> vector<256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_reduce_dim_1"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %71 = "arith.constant"() <{value = dense<[[0], [16], [32], [48], [64], [80], [96], [112], [128], [144], [160], [176], [192], [208], [224], [240], [256], [272], [288], [304], [320], [336], [352], [368], [384], [400], [416], [432], [448], [464], [480], [496]]> : vector<32x1xindex>}> : () -> vector<32x1xindex>
      %72 = "xegpu.convert_layout"(%71) <{input_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>, target_layout = #xegpu.layout<sg_layout = [8, 1], sg_data = [2, 1]>}> : (vector<32x1xindex>) -> vector<32x1xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "non_splat_constant"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg19: memref<256x128xf32>):
      %67 = "xegpu.create_nd_tdesc"(%arg19) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<256x128xf32>
      %68 = "xegpu.load_nd"(%67) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [32, 16], lane_layout = [16, 1], lane_data = [1, 1], order = [0, 1]>}> : (!xegpu.tensor_desc<256x128xf32>) -> vector<256x128xf32>
      %69 = "vector.transpose"(%68) <{permutation = array<i64: 1, 0>}> : (vector<256x128xf32>) -> vector<128x256xf32>
      %70 = "xegpu.convert_layout"(%69) <{input_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 8], sg_data = [16, 32], lane_layout = [1, 16], lane_data = [1, 1]>}> : (vector<128x256xf32>) -> vector<128x256xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_transpose"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %65 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16, 16>}> : () -> vector<256x128xi1>
      %66 = "xegpu.convert_layout"(%65) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %62 = "arith.constant"() <{value = 16 : index}> : () -> index
      %63 = "vector.create_mask"(%62, %62) : (index, index) -> vector<256x128xi1>
      %64 = "xegpu.convert_layout"(%63) <{input_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 16]>}> : (vector<256x128xi1>) -> vector<256x128xi1>
      "gpu.return"() : () -> ()
    }) {sym_name = "vector_create_mask_2D"} : () -> ()
    "gpu.func"() <{function_type = (memref<4096x128xf32>, memref<4096x128xf32>) -> ()}> ({
    ^bb0(%arg17: memref<4096x128xf32>, %arg18: memref<4096x128xf32>):
      %54 = "arith.constant"() <{value = dense<0xFF800000> : vector<256xf32>}> : () -> vector<256xf32>
      %55 = "gpu.block_id"() <{dimension = #gpu<dim x>}> : () -> index
      %56 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      %57 = "xegpu.load_nd"(%56, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (!xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> vector<256x128xf32>
      %58 = "vector.multi_reduction"(%57, %54) <{kind = #vector.kind<minnumf>, reduction_dims = array<i64: 1>}> : (vector<256x128xf32>, vector<256xf32>) -> vector<256xf32>
      %59 = "vector.shape_cast"(%58) : (vector<256xf32>) -> vector<256x1xf32>
      %60 = "vector.broadcast"(%59) : (vector<256x1xf32>) -> vector<256x128xf32>
      %61 = "xegpu.create_nd_tdesc"(%arg17) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4096x128xf32>) -> !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>
      "xegpu.store_nd"(%60, %61, %55) <{const_offsets = array<i64: -9223372036854775808, 0>, layout = #xegpu.layout<sg_layout = [32, 1], sg_data = [8, 128], inst_data = [8, 16]>}> : (vector<256x128xf32>, !xegpu.tensor_desc<256x128xf32, #xegpu.block_tdesc_attr<boundary_check = false>>, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "distribute_shapecast_expandunitdims_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<2048xf32, 1>) -> (), kernel}> ({
    ^bb0(%arg16: memref<2048xf32, 1>):
      %48 = "arith.constant"() <{value = dense<0> : vector<8x256xindex>}> : () -> vector<8x256xindex>
      %49 = "arith.constant"() <{value = dense<0.000000e+00> : vector<8xf32>}> : () -> vector<8xf32>
      %50 = "arith.constant"() <{value = dense<true> : vector<8x256xi1>}> : () -> vector<8x256xi1>
      %51 = "xegpu.load"(%arg16, %48, %50) <{layout = #xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>}> : (memref<2048xf32, 1>, vector<8x256xindex>, vector<8x256xi1>) -> vector<8x256xf32>
      %52 = "vector.multi_reduction"(%51, %49) <{kind = #vector.kind<add>, reduction_dims = array<i64: 1>}> : (vector<8x256xf32>, vector<8xf32>) -> vector<8xf32>
      %53 = "xegpu.convert_layout"(%52) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [1, 16], sg_data = [4, 16]>, dims = [1]>}> : (vector<8xf32>) -> vector<8xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "reduction_cross_sg_rr"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %46 = "arith.constant"() <{value = dense<0> : vector<8xindex>}> : () -> vector<8xindex>
      %47 = "xegpu.convert_layout"(%46) <{input_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>, target_layout = #xegpu.slice<#xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4], order = [0, 1]>, dims = [0]>}> : (vector<8xindex>) -> vector<8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "splat_constant"} : () -> ()
    "gpu.func"() <{function_type = () -> ()}> ({
      %43 = "vector.step"() : () -> vector<8xindex>
      %44 = "vector.broadcast"(%43) : (vector<8xindex>) -> vector<256x8xindex>
      %45 = "xegpu.convert_layout"(%44) <{input_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>, target_layout = #xegpu.layout<sg_layout = [16, 1], sg_data = [16, 4]>}> : (vector<256x8xindex>) -> vector<256x8xindex>
      "gpu.return"() : () -> ()
    }) {sym_name = "step_broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<256x128xf32>) -> ()}> ({
    ^bb0(%arg15: memref<256x128xf32>):
      %42 = "xegpu.create_nd_tdesc"(%arg15) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<256x128xf32>) -> !xegpu.tensor_desc<128x64xf32, #xegpu.layout<sg_layout = [8, 4], sg_data = [16, 64]>>
      "gpu.return"() : () -> ()
    }) {sym_name = "create_nd_tdesc_with_shared_data"} : () -> ()
    "gpu.func"() <{function_type = (memref<128x1xf32>) -> ()}> ({
    ^bb0(%arg14: memref<128x1xf32>):
      %38 = "xegpu.create_nd_tdesc"(%arg14) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<128x1xf32>) -> !xegpu.tensor_desc<128x1xf32>
      %39 = "xegpu.load_nd"(%38) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 1], lane_layout = [8, 1], lane_data = [1, 1]>}> : (!xegpu.tensor_desc<128x1xf32>) -> vector<128x1xf32>
      %40 = "vector.broadcast"(%39) : (vector<128x1xf32>) -> vector<128x64xf32>
      %41 = "xegpu.convert_layout"(%40) <{input_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>, target_layout = #xegpu.layout<sg_layout = [4, 1], sg_data = [16, 32], lane_layout = [8, 1], lane_data = [1, 1]>}> : (vector<128x64xf32>) -> vector<128x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "broadcast"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg11: memref<1024xf32>, %arg12: memref<1024xf32>):
      %30 = "arith.constant"() <{value = 1 : index}> : () -> index
      %31 = "arith.constant"() <{value = 10 : index}> : () -> index
      %32 = "arith.constant"() <{value = 0 : index}> : () -> index
      %33 = "arith.constant"() <{value = 256 : index}> : () -> index
      %34 = "arith.constant"() <{value = 1024 : index}> : () -> index
      %35 = "xegpu.create_nd_tdesc"(%arg11) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %36 = "xegpu.create_nd_tdesc"(%arg12) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      "scf.for"(%32, %34, %33) ({
      ^bb0(%arg13: index):
        %37 = "xegpu.load_nd"(%35, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "xegpu.store_nd"(%37, %36, %arg13) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_for"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg5: memref<1024xf32>, %arg6: memref<1024xf32>):
      %19 = "arith.constant"() <{value = 1 : i32}> : () -> i32
      %20 = "arith.constant"() <{value = 10 : i32}> : () -> i32
      %21 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      %22 = "arith.constant"() <{value = 256 : index}> : () -> index
      %23 = "xegpu.create_nd_tdesc"(%arg5) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %24 = "xegpu.load_nd"(%23) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
      %25 = "xegpu.create_nd_tdesc"(%arg6) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %26:2 = "scf.while"(%24, %21) ({
      ^bb0(%arg9: vector<256xf32>, %arg10: i32):
        %29 = "arith.cmpi"(%arg10, %20) <{predicate = 2 : i64}> : (i32, i32) -> i1
        "scf.condition"(%29, %arg9, %arg10) : (i1, vector<256xf32>, i32) -> ()
      }, {
      ^bb0(%arg7: vector<256xf32>, %arg8: i32):
        "xegpu.store_nd"(%arg7, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
        %27 = "arith.addi"(%arg8, %19) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %28 = "xegpu.load_nd"(%23, %22) <{const_offsets = array<i64: -9223372036854775808>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>, index) -> vector<256xf32>
        "scf.yield"(%28, %27) : (vector<256xf32>, i32) -> ()
      }) : (vector<256xf32>, i32) -> (vector<256xf32>, i32)
      "xegpu.store_nd"(%26#0, %25) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_while_and_condition"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg3: memref<1024xf32>, %arg4: memref<1024xf32>):
      %11 = "arith.constant"() <{value = 10 : index}> : () -> index
      %12 = "gpu.subgroup_id"() : () -> index
      %13 = "xegpu.create_nd_tdesc"(%arg3) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %14 = "xegpu.create_nd_tdesc"(%arg4) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32>
      %15 = "arith.cmpi"(%12, %11) <{predicate = 0 : i64}> : (index, index) -> i1
      %16 = "scf.if"(%15) ({
        %18 = "xegpu.load_nd"(%13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%18) : (vector<256xf32>) -> ()
      }, {
        %17 = "xegpu.load_nd"(%14) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32>) -> vector<256xf32>
        "scf.yield"(%17) : (vector<256xf32>) -> ()
      }) : (i1) -> vector<256xf32>
      "xegpu.store_nd"(%16, %13) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if"} : () -> ()
    "gpu.func"() <{function_type = (memref<1024xf32>, memref<1024xf32>) -> ()}> ({
    ^bb0(%arg1: memref<1024xf32>, %arg2: memref<1024xf32>):
      %3 = "arith.constant"() <{value = 10 : index}> : () -> index
      %4 = "gpu.subgroup_id"() : () -> index
      %5 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      %6 = "xegpu.load_nd"(%5) <{const_offsets = array<i64: 0>, layout = #xegpu.layout<sg_layout = [8], sg_data = [16]>}> : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> vector<256xf32>
      %7 = "arith.cmpi"(%4, %3) <{predicate = 0 : i64}> : (index, index) -> i1
      %8 = "scf.if"(%7) ({
        %10 = "xegpu.create_nd_tdesc"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%10) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }, {
        %9 = "xegpu.create_nd_tdesc"(%arg2) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<1024xf32>) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
        "scf.yield"(%9) : (!xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      }) : (i1) -> !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>
      "xegpu.store_nd"(%6, %8) <{const_offsets = array<i64: 0>}> : (vector<256xf32>, !xegpu.tensor_desc<256xf32, #xegpu.layout<sg_layout = [8], sg_data = [16]>>) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "scf_if_tensor_desc"} : () -> ()
    "gpu.func"() <{function_type = (memref<32x64xf32>) -> ()}> ({
    ^bb0(%arg0: memref<32x64xf32>):
      %0 = "xegpu.create_nd_tdesc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<32x64xf32>) -> !xegpu.tensor_desc<32x64xf32>
      %1 = "xegpu.load_nd"(%0) <{const_offsets = array<i64: 0, 0>, layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>}> : (!xegpu.tensor_desc<32x64xf32>) -> vector<32x64xf32>
      %2 = "xegpu.convert_layout"(%1) <{input_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [16, 16]>, target_layout = #xegpu.layout<sg_layout = [2, 2], sg_data = [16, 16], inst_data = [8, 16]>}> : (vector<32x64xf32>) -> vector<32x64xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "convert_layout_optimal"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_8 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw addf %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw addf %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 0 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_9 {
            input: r#"gpu.module @m {
  gpu.func @f() {
    %a = arith.constant 1 : i8
    %b = arith.constant 16 : i8
    %n = xegpu.init_nbarrier %a, %b : i8, i8 -> !xegpu.nbarrier
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f() {
      %c1_i8 = arith.constant 1 : i8
      %c16_i8 = arith.constant 16 : i8
      %0 = xegpu.init_nbarrier %c1_i8, %c16_i8 : i8, i8 -> !xegpu.nbarrier
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = () -> ()}> ({
      %0 = "arith.constant"() <{value = 1 : i8}> : () -> i8
      %1 = "arith.constant"() <{value = 16 : i8}> : () -> i8
      %2 = "xegpu.init_nbarrier"(%0, %1) : (i8, i8) -> !xegpu.nbarrier
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_10 {
            input: r#"gpu.module @m {
  gpu.func @f(%n: !xegpu.nbarrier) {
    xegpu.nbarrier_arrive %n : !xegpu.nbarrier
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.nbarrier) {
      xegpu.nbarrier_arrive %arg0 : !xegpu.nbarrier
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.nbarrier) -> ()}> ({
    ^bb0(%arg0: !xegpu.nbarrier):
      "xegpu.nbarrier_arrive"(%arg0) : (!xegpu.nbarrier) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_11 {
            input: r#"gpu.module @m {
  gpu.func @f(%n: !xegpu.nbarrier) {
    xegpu.nbarrier_wait %n : !xegpu.nbarrier
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.nbarrier) {
      xegpu.nbarrier_wait %arg0 : !xegpu.nbarrier
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.nbarrier) -> ()}> ({
    ^bb0(%arg0: !xegpu.nbarrier):
      "xegpu.nbarrier_wait"(%arg0) : (!xegpu.nbarrier) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_dialect_cover_12 {
            input: r#"gpu.module @m {
  gpu.func @f(%a: vector<8x16xf16>) {
    %r = xegpu.truncf %a : vector<8x16xf16> -> vector<8x16xf8E5M2>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: vector<8x16xf16>) {
      %0 = xegpu.truncf %arg0 : vector<8x16xf16> -> vector<8x16xf8E5M2>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (vector<8x16xf16>) -> ()}> ({
    ^bb0(%arg0: vector<8x16xf16>):
      %0 = "xegpu.truncf"(%arg0) : (vector<8x16xf16>) -> vector<8x16xf8E5M2>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_3 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw addi %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw addi %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 1 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_4 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw andi %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw andi %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 2 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_5 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw assign %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw assign %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 3 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_6 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw maxs %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw maxs %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 6 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_7 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw maxu %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw maxu %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 7 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_8 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw mins %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw mins %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 10 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_9 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw minu %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw minu %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 11 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_10 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw mulf %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw mulf %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 12 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_11 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw muli %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw muli %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 13 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_12 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw ori %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw ori %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 14 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept xegpu_types_cover_13 {
            input: r#"gpu.module @m {
  gpu.func @f(%t: !xegpu.tensor_desc<16xf32>, %v: vector<16xf32>, %m: vector<16xi1>) {
    %r = xegpu.atomic_rmw xori %t, %m, %v : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @m {
    gpu.func @f(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>) {
      %0 = xegpu.atomic_rmw xori %arg0, %arg2, %arg1 : !xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32> -> vector<16xf32>
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "m"}> ({
    "gpu.func"() <{function_type = (!xegpu.tensor_desc<16xf32>, vector<16xf32>, vector<16xi1>) -> ()}> ({
    ^bb0(%arg0: !xegpu.tensor_desc<16xf32>, %arg1: vector<16xf32>, %arg2: vector<16xi1>):
      %0 = "xegpu.atomic_rmw"(%arg0, %arg2, %arg1) <{kind = 15 : i64}> : (!xegpu.tensor_desc<16xf32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
      "gpu.return"() : () -> ()
    }) {sym_name = "f"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl crate::VerifyDialect for XegpuDialect<'_> {}
