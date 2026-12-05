//! The `vector` dialect, as upstream's `VectorOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Attribute;
use crate::Dim;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::ShapedKind;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::print::Printer;
use crate::Sep;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::BlockId;
use mlirformat::RegionId;

mod _syntax;
pub use _syntax::*;
mod bitcast;
pub use bitcast::*;
mod broadcast;
pub use broadcast::*;
mod compressstore;
pub use compressstore::*;
mod constant_mask;
pub use constant_mask::*;
mod contract;
pub use contract::*;
mod create_mask;
pub use create_mask::*;
mod deinterleave;
pub use deinterleave::*;
mod expandload;
pub use expandload::*;
mod extract;
pub use extract::*;
mod extract_strided_slice;
pub use extract_strided_slice::*;
mod fma;
pub use fma::*;
mod from_elements;
pub use from_elements::*;
mod gather;
pub use gather::*;
mod insert;
pub use insert::*;
mod insert_strided_slice;
pub use insert_strided_slice::*;
mod interleave;
pub use interleave::*;
mod load;
pub use load::*;
mod mask;
pub use mask::*;
mod maskedload;
pub use maskedload::*;
mod maskedstore;
pub use maskedstore::*;
mod multi_reduction;
pub use multi_reduction::*;
mod outerproduct;
pub use outerproduct::*;
mod print;
pub use print::*;
mod reduction;
pub use reduction::*;
mod scalable_extract;
pub use scalable_extract::*;
mod scalable_insert;
pub use scalable_insert::*;
mod scan;
pub use scan::*;
mod scatter;
pub use scatter::*;
mod shape_cast;
pub use shape_cast::*;
mod shuffle;
pub use shuffle::*;
mod step;
pub use step::*;
mod store;
pub use store::*;
mod to_elements;
pub use to_elements::*;
mod transfer_read;
pub use transfer_read::*;
mod transfer_write;
pub use transfer_write::*;
mod transpose;
pub use transpose::*;
mod type_cast;
pub use type_cast::*;
mod vscale;
pub use vscale::*;
mod r#yield;
pub use r#yield::*;

/// The `vector` dialect.
#[mlir::dialect(
    "vector",
    ops = [
        VectorScaleOp<'a>,
        BitCastOp<'a>,
        BroadcastOp<'a>,
        CompressStoreOp<'a>,
        ConstantMaskOp<'a>,
        ContractionOp<'a>,
        CreateMaskOp<'a>,
        DeinterleaveOp<'a>,
        ExpandLoadOp<'a>,
        ExtractOp<'a>,
        ExtractStridedSliceOp<'a>,
        FMAOp<'a>,
        FromElementsOp<'a>,
        GatherOp<'a>,
        InsertOp<'a>,
        InsertStridedSliceOp<'a>,
        InterleaveOp<'a>,
        LoadOp<'a>,
        MaskOp<'a>,
        MaskedLoadOp<'a>,
        MaskedStoreOp<'a>,
        MultiDimReductionOp<'a>,
        OuterProductOp<'a>,
        PrintOp<'a>,
        ReductionOp<'a>,
        ScalableExtractOp<'a>,
        ScalableInsertOp<'a>,
        ScanOp<'a>,
        ScatterOp<'a>,
        ShapeCastOp<'a>,
        crate::dialects::vector::Shuffle<'a>,
        StepOp<'a>,
        StoreOp<'a>,
        ToElementsOp<'a>,
        TransferReadOp<'a>,
        TransferWriteOp<'a>,
        TransposeOp<'a>,
        TypeCastOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        ConditionallySpeculatable(
            TransferReadOp,
            TransferWriteOp
        ),
        MemoryEffectOpInterface(
            TransferReadOp,
            TransferWriteOp
        )
    ]
)]
pub enum VectorDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept vector_combined_0 {
            input: r#"func.func @vector_reduction(%laneid: index, %m0: memref<4x2x32xf32>, %m1: memref<f32>) {
  %c0 = arith.constant 0: index
  %f0 = arith.constant 0.0: f32
  gpu.warp_execute_on_lane_0(%laneid)[32] {
    %0 = vector.transfer_read %m0[%c0, %c0, %c0], %f0 {in_bounds = [true]} : memref<4x2x32xf32>, vector<32xf32>
    %1 = vector.transfer_read %m1[], %f0 : memref<f32>, vector<f32>
    %2 = vector.extract %1[] : f32 from vector<f32>
    %3 = vector.reduction <add>, %0 : vector<32xf32> into f32
    %4 = arith.addf %3, %2 : f32
    %5 = vector.broadcast %4 : f32 to vector<f32>
    vector.transfer_write %5, %m1[] : vector<f32>, memref<f32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @vector_reduction(%arg0: index, %arg1: memref<4x2x32xf32>, %arg2: memref<f32>) {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    gpu.warp_execute_on_lane_0(%arg0)[32] {
      %0 = vector.transfer_read %arg1[%c0, %c0, %c0], %cst {in_bounds = [true]} : memref<4x2x32xf32>, vector<32xf32>
      %1 = vector.transfer_read %arg2[], %cst : memref<f32>, vector<f32>
      %2 = vector.extract %1[] : f32 from vector<f32>
      %3 = vector.reduction <add>, %0 : vector<32xf32> into f32
      %4 = arith.addf %3, %2 : f32
      %5 = vector.broadcast %4 : f32 to vector<f32>
      vector.transfer_write %5, %arg2[] : vector<f32>, memref<f32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d2)>
#map1 = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<4x2x32xf32>, memref<f32>) -> (), sym_name = "vector_reduction"}> ({
  ^bb0(%arg0: index, %arg1: memref<4x2x32xf32>, %arg2: memref<f32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "gpu.warp_execute_on_lane_0"(%arg0) <{warp_size = 32 : i64}> ({
      %2 = "vector.transfer_read"(%arg1, %0, %0, %0, %1) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 3, 1, 0>, permutation_map = #map}> : (memref<4x2x32xf32>, index, index, index, f32) -> vector<32xf32>
      %3 = "vector.transfer_read"(%arg2, %1) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 0, 1, 0>, permutation_map = #map1}> : (memref<f32>, f32) -> vector<f32>
      %4 = "vector.extract"(%3) <{static_position = array<i64>}> : (vector<f32>) -> f32
      %5 = "vector.reduction"(%2) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<add>}> : (vector<32xf32>) -> f32
      %6 = "arith.addf"(%5, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %7 = "vector.broadcast"(%6) : (f32) -> vector<f32>
      "vector.transfer_write"(%7, %arg2) <{in_bounds = [], operandSegmentSizes = array<i32: 1, 1, 0, 0>, permutation_map = #map1}> : (vector<f32>, memref<f32>) -> ()
      "gpu.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_combined_1 {
            input: r#"func.func @entry() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c1_i32 = arith.constant 1 : i32

  %svl_s = arm_sme.streaming_vl <word>

  %mem1 = memref.alloca(%svl_s, %svl_s) : memref<?x?xi32>

  %init_0 = arith.constant 0 : i32
  scf.for %i = %c0 to %svl_s step %c1 iter_args(%val = %init_0) -> (i32) {
    %splat_val = vector.broadcast %val : i32 to vector<[4]xi32>
    vector.store %splat_val, %mem1[%i, %c0] : memref<?x?xi32>, vector<[4]xi32>
    %val_next = arith.addi %val, %c1_i32 : i32
    scf.yield %val_next : i32
  }

  %tile = vector.load %mem1[%c0, %c0] : memref<?x?xi32>, vector<[4]x[4]xi32>

  %transposed_tile = vector.transpose %tile, [1, 0] : vector<[4]x[4]xi32> to vector<[4]x[4]xi32>

  vector.print str "TILE BEGIN\n"
  vector.print %tile : vector<[4]x[4]xi32>
  vector.print str "TILE END\n"

  vector.print str "TILE BEGIN\n"
  vector.print %transposed_tile : vector<[4]x[4]xi32>
  vector.print str "TILE END\n"

  return
}
"#,
            custom: r#"module {
  func.func @entry() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c1_i32 = arith.constant 1 : i32
    %0 = arm_sme.streaming_vl <word>
    %alloca = memref.alloca(%0, %0) : memref<?x?xi32>
    %c0_i32 = arith.constant 0 : i32
    %1 = scf.for %arg0 = %c0 to %0 step %c1 iter_args(%arg1 = %c0_i32) -> (i32) {
      %4 = vector.broadcast %arg1 : i32 to vector<[4]xi32>
      vector.store %4, %alloca[%arg0, %c0] : memref<?x?xi32>, vector<[4]xi32>
      %5 = arith.addi %arg1, %c1_i32 : i32
      scf.yield %5 : i32
    }
    %2 = vector.load %alloca[%c0, %c0] : memref<?x?xi32>, vector<[4]x[4]xi32>
    %3 = vector.transpose %2, [1, 0] : vector<[4]x[4]xi32> to vector<[4]x[4]xi32>
    vector.print str "TILE BEGIN\0A"
    vector.print %2 : vector<[4]x[4]xi32>
    vector.print str "TILE END\0A"
    vector.print str "TILE BEGIN\0A"
    vector.print %3 : vector<[4]x[4]xi32>
    vector.print str "TILE END\0A"
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<word>}> : () -> index
    %4 = "memref.alloca"(%3, %3) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xi32>
    %5 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %6 = "scf.for"(%0, %3, %1, %5) ({
    ^bb0(%arg0: index, %arg1: i32):
      %9 = "vector.broadcast"(%arg1) : (i32) -> vector<[4]xi32>
      "vector.store"(%9, %4, %arg0, %0) : (vector<[4]xi32>, memref<?x?xi32>, index, index) -> ()
      %10 = "arith.addi"(%arg1, %2) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "scf.yield"(%10) : (i32) -> ()
    }) : (index, index, index, i32) -> i32
    %7 = "vector.load"(%4, %0, %0) : (memref<?x?xi32>, index, index) -> vector<[4]x[4]xi32>
    %8 = "vector.transpose"(%7) <{permutation = array<i64: 1, 0>}> : (vector<[4]x[4]xi32>) -> vector<[4]x[4]xi32>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "TILE BEGIN\0A"}> : () -> ()
    "vector.print"(%7) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]x[4]xi32>) -> ()
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "TILE END\0A"}> : () -> ()
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "TILE BEGIN\0A"}> : () -> ()
    "vector.print"(%8) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]x[4]xi32>) -> ()
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "TILE END\0A"}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_combined_2 {
            input: r#"func.func @vector_gather(%arg0: tensor<64xf32>, %arg1: tensor<3xf32>) -> tensor<3xf32> {
  %c0 = arith.constant 0 : index
  %cst = arith.constant 0.000000e+00 : f32
  %c3 = arith.constant 3 : index
  %0 = vector.create_mask %c3 : vector<4xi1>
  %1 = vector.mask %0 { vector.transfer_read %arg1[%c0], %cst {in_bounds = [true]} : tensor<3xf32>, vector<4xf32> } : vector<4xi1> -> vector<4xf32>
  %cst_0 = arith.constant dense<[0, 1, 2, 3]> : vector<4xindex>
  %cst_1 = arith.constant dense<true> : vector<4xi1>
  %cst_2 = arith.constant dense<0.000000e+00> : vector<4xf32>
  %c0_3 = arith.constant 0 : index
  %2 = vector.mask %0 { vector.gather %arg0[%c0_3] [%cst_0], %cst_1, %cst_2 : tensor<64xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32> into vector<4xf32> } : vector<4xi1> -> vector<4xf32>
  %c0_4 = arith.constant 0 : index
  %3 = vector.mask %0 { vector.transfer_write %2, %arg1[%c0_4] {in_bounds = [true]} : vector<4xf32>, tensor<3xf32> } : vector<4xi1> -> tensor<3xf32>
  return %3 : tensor<3xf32>
}
"#,
            custom: r#"module {
  func.func @vector_gather(%arg0: tensor<64xf32>, %arg1: tensor<3xf32>) -> tensor<3xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %c3 = arith.constant 3 : index
    %0 = vector.create_mask %c3 : vector<4xi1>
    %1 = vector.mask %0 { vector.transfer_read %arg1[%c0], %cst {in_bounds = [true]} : tensor<3xf32>, vector<4xf32> } : vector<4xi1> -> vector<4xf32>
    %cst_0 = arith.constant dense<[0, 1, 2, 3]> : vector<4xindex>
    %cst_1 = arith.constant dense<true> : vector<4xi1>
    %cst_2 = arith.constant dense<0.000000e+00> : vector<4xf32>
    %c0_3 = arith.constant 0 : index
    %2 = vector.mask %0 { vector.gather %arg0[%c0_3] [%cst_0], %cst_1, %cst_2 : tensor<64xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32> into vector<4xf32> } : vector<4xi1> -> vector<4xf32>
    %c0_4 = arith.constant 0 : index
    %3 = vector.mask %0 { vector.transfer_write %2, %arg1[%c0_4] {in_bounds = [true]} : vector<4xf32>, tensor<3xf32> } : vector<4xi1> -> tensor<3xf32>
    return %3 : tensor<3xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>, tensor<3xf32>) -> tensor<3xf32>, sym_name = "vector_gather"}> ({
  ^bb0(%arg0: tensor<64xf32>, %arg1: tensor<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 3 : index}> : () -> index
    %3 = "vector.create_mask"(%2) : (index) -> vector<4xi1>
    %4 = "vector.mask"(%3) ({
      %14 = "vector.transfer_read"(%arg1, %0, %1) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (tensor<3xf32>, index, f32) -> vector<4xf32>
      "vector.yield"(%14) : (vector<4xf32>) -> ()
    }) : (vector<4xi1>) -> vector<4xf32>
    %5 = "arith.constant"() <{value = dense<[0, 1, 2, 3]> : vector<4xindex>}> : () -> vector<4xindex>
    %6 = "arith.constant"() <{value = dense<true> : vector<4xi1>}> : () -> vector<4xi1>
    %7 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %8 = "arith.constant"() <{value = 0 : index}> : () -> index
    %9 = "vector.mask"(%3) ({
      %13 = "vector.gather"(%arg0, %8, %5, %6, %7) : (tensor<64xf32>, index, vector<4xindex>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
      "vector.yield"(%13) : (vector<4xf32>) -> ()
    }) : (vector<4xi1>) -> vector<4xf32>
    %10 = "arith.constant"() <{value = 0 : index}> : () -> index
    %11 = "vector.mask"(%3) ({
      %12 = "vector.transfer_write"(%9, %arg1, %10) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<4xf32>, tensor<3xf32>, index) -> tensor<3xf32>
      "vector.yield"(%12) : (tensor<3xf32>) -> ()
    }) : (vector<4xi1>) -> tensor<3xf32>
    "func.return"(%11) : (tensor<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_0 {
            input: r#"func.func @extract_element_0d(%a: vector<f32>) {
  %1 = vector.extract %a[] : f32 from vector<f32>
  vector.print %1: f32
  return
}

func.func @insert_element_0d(%a: f32, %b: vector<f32>) -> (vector<f32>) {
  %1 = vector.insert %a, %b[] : f32 into vector<f32>
  return %1: vector<f32>
}

func.func @print_vector_0d(%a: vector<f32>) {
  vector.print %a: vector<f32>
  return
}

func.func @broadcast_0d(%a: f32) {
  %1 = vector.broadcast %a : f32 to vector<f32>
  vector.print %1: vector<f32>

  %2 = vector.broadcast %1 : vector<f32> to vector<f32>
  vector.print %2: vector<f32>

  %3 = vector.broadcast %1 : vector<f32> to vector<1xf32>
  vector.print %3: vector<1xf32>

  %4 = vector.broadcast %1 : vector<f32> to vector<2xf32>
  vector.print %4: vector<2xf32>

  %5 = vector.broadcast %1 : vector<f32> to vector<2x1xf32>
  vector.print %5: vector<2x1xf32>

  %6 = vector.broadcast %1 : vector<f32> to vector<2x3xf32>
  vector.print %6: vector<2x3xf32>
  return
}

func.func @bitcast_0d() {
  %0 = arith.constant 42 : i32
  %1 = arith.constant dense<0> : vector<i32>
  %2 = vector.insert %0, %1[] : i32 into vector<i32>
  %3 = vector.bitcast %2 : vector<i32> to vector<f32>
  %4 = vector.extract %3[] : f32 from vector<f32>
  %5 = arith.bitcast %4 : f32 to i32
  vector.print %5: i32
  return
}

func.func @constant_mask_0d() {
  %1 = vector.constant_mask [0] : vector<i1>
  vector.print %1: vector<i1>
  %2 = vector.constant_mask [1] : vector<i1>
  vector.print %2: vector<i1>
  return
}

func.func @arith_cmpi_0d(%smaller : vector<i32>, %bigger : vector<i32>) {
  %0 = arith.cmpi ult, %smaller, %bigger : vector<i32>
  vector.print %0: vector<i1>

  %1 = arith.cmpi ugt, %smaller, %bigger : vector<i32>
  vector.print %1: vector<i1>

  %2 = arith.cmpi eq, %smaller, %bigger : vector<i32>
  vector.print %2: vector<i1>

  return
}

func.func @create_mask_0d(%zero : index, %one : index) {
  %zero_mask = vector.create_mask %zero : vector<i1>
  vector.print %zero_mask : vector<i1>

  %one_mask = vector.create_mask %one : vector<i1>
  vector.print %one_mask : vector<i1>

  return
}

func.func @reduce_add(%arg0: vector<f32>) {
  %0 = vector.reduction <add>, %arg0 : vector<f32> into f32
  vector.print %0 : f32
  return
}

func.func @fma_0d(%four: vector<f32>) {
  %0 = vector.fma %four, %four, %four : vector<f32>
  // 4 * 4 + 4 = 20
  vector.print %0: vector<f32>
  return
}

func.func @transpose_0d(%arg: vector<i32>) {
  %1 = vector.transpose %arg, [] : vector<i32> to vector<i32>
  vector.print %1: vector<i32>
  return
}

func.func @shuffle_0d(%v0: vector<i32>, %v1: vector<i32>) {
  %1 = vector.shuffle %v0, %v1 [0, 1, 0] : vector<i32>, vector<i32>
  vector.print %1: vector<3xi32>
  return
}

func.func @entry() {
  %0 = arith.constant 42.0 : f32
  %1 = arith.constant dense<0.0> : vector<f32>
  %2 = call  @insert_element_0d(%0, %1) : (f32, vector<f32>) -> (vector<f32>)
  call  @extract_element_0d(%2) : (vector<f32>) -> ()

  %3 = arith.constant dense<42.0> : vector<f32>
  call  @print_vector_0d(%3) : (vector<f32>) -> ()

  %4 = arith.constant 42.0 : f32

  // Warning: these must be called in their textual order of definition in the
  // file to not mess up FileCheck.
  call  @broadcast_0d(%4) : (f32) -> ()
  call  @bitcast_0d() : () -> ()
  call  @constant_mask_0d() : () -> ()

  %smaller = arith.constant dense<42> : vector<i32>
  %bigger = arith.constant dense<4242> : vector<i32>
  call  @arith_cmpi_0d(%smaller, %bigger) : (vector<i32>, vector<i32>) -> ()

  %zero_idx = arith.constant 0 : index
  %one_idx = arith.constant 1 : index
  call  @create_mask_0d(%zero_idx, %one_idx) : (index, index) -> ()

  %red_array = arith.constant dense<5.0> : vector<f32>
  call  @reduce_add(%red_array) : (vector<f32>) -> ()

  %5 = arith.constant dense<4.0> : vector<f32>
  call  @fma_0d(%5) : (vector<f32>) -> ()
  %6 = arith.constant dense<42> : vector<i32>
  %7 = arith.constant dense<43> : vector<i32>
  call @transpose_0d(%6) : (vector<i32>) -> ()
  call @shuffle_0d(%6, %7) : (vector<i32>, vector<i32>) -> ()

  return
}
"#,
            custom: r#"module {
  func.func @extract_element_0d(%arg0: vector<f32>) {
    %0 = vector.extract %arg0[] : f32 from vector<f32>
    vector.print %0 : f32
    return
  }
  func.func @insert_element_0d(%arg0: f32, %arg1: vector<f32>) -> vector<f32> {
    %0 = vector.insert %arg0, %arg1 [] : f32 into vector<f32>
    return %0 : vector<f32>
  }
  func.func @print_vector_0d(%arg0: vector<f32>) {
    vector.print %arg0 : vector<f32>
    return
  }
  func.func @broadcast_0d(%arg0: f32) {
    %0 = vector.broadcast %arg0 : f32 to vector<f32>
    vector.print %0 : vector<f32>
    %1 = vector.broadcast %0 : vector<f32> to vector<f32>
    vector.print %1 : vector<f32>
    %2 = vector.broadcast %0 : vector<f32> to vector<1xf32>
    vector.print %2 : vector<1xf32>
    %3 = vector.broadcast %0 : vector<f32> to vector<2xf32>
    vector.print %3 : vector<2xf32>
    %4 = vector.broadcast %0 : vector<f32> to vector<2x1xf32>
    vector.print %4 : vector<2x1xf32>
    %5 = vector.broadcast %0 : vector<f32> to vector<2x3xf32>
    vector.print %5 : vector<2x3xf32>
    return
  }
  func.func @bitcast_0d() {
    %c42_i32 = arith.constant 42 : i32
    %cst = arith.constant dense<0> : vector<i32>
    %0 = vector.insert %c42_i32, %cst [] : i32 into vector<i32>
    %1 = vector.bitcast %0 : vector<i32> to vector<f32>
    %2 = vector.extract %1[] : f32 from vector<f32>
    %3 = arith.bitcast %2 : f32 to i32
    vector.print %3 : i32
    return
  }
  func.func @constant_mask_0d() {
    %0 = vector.constant_mask [0] : vector<i1>
    vector.print %0 : vector<i1>
    %1 = vector.constant_mask [1] : vector<i1>
    vector.print %1 : vector<i1>
    return
  }
  func.func @arith_cmpi_0d(%arg0: vector<i32>, %arg1: vector<i32>) {
    %0 = arith.cmpi ult, %arg0, %arg1 : vector<i32>
    vector.print %0 : vector<i1>
    %1 = arith.cmpi ugt, %arg0, %arg1 : vector<i32>
    vector.print %1 : vector<i1>
    %2 = arith.cmpi eq, %arg0, %arg1 : vector<i32>
    vector.print %2 : vector<i1>
    return
  }
  func.func @create_mask_0d(%arg0: index, %arg1: index) {
    %0 = vector.create_mask %arg0 : vector<i1>
    vector.print %0 : vector<i1>
    %1 = vector.create_mask %arg1 : vector<i1>
    vector.print %1 : vector<i1>
    return
  }
  func.func @reduce_add(%arg0: vector<f32>) {
    %0 = vector.reduction <add>, %arg0 : vector<f32> into f32
    vector.print %0 : f32
    return
  }
  func.func @fma_0d(%arg0: vector<f32>) {
    %0 = vector.fma %arg0, %arg0, %arg0 : vector<f32>
    vector.print %0 : vector<f32>
    return
  }
  func.func @transpose_0d(%arg0: vector<i32>) {
    %0 = vector.transpose %arg0, [] : vector<i32> to vector<i32>
    vector.print %0 : vector<i32>
    return
  }
  func.func @shuffle_0d(%arg0: vector<i32>, %arg1: vector<i32>) {
    %0 = vector.shuffle %arg0, %arg1 [0, 1, 0] : vector<i32>, vector<i32>
    vector.print %0 : vector<3xi32>
    return
  }
  func.func @entry() {
    %cst = arith.constant 4.200000e+01 : f32
    %cst_0 = arith.constant dense<0.000000e+00> : vector<f32>
    %0 = call @insert_element_0d(%cst, %cst_0) : (f32, vector<f32>) -> vector<f32>
    call @extract_element_0d(%0) : (vector<f32>) -> ()
    %cst_1 = arith.constant dense<4.200000e+01> : vector<f32>
    call @print_vector_0d(%cst_1) : (vector<f32>) -> ()
    %cst_2 = arith.constant 4.200000e+01 : f32
    call @broadcast_0d(%cst_2) : (f32) -> ()
    call @bitcast_0d() : () -> ()
    call @constant_mask_0d() : () -> ()
    %cst_3 = arith.constant dense<42> : vector<i32>
    %cst_4 = arith.constant dense<4242> : vector<i32>
    call @arith_cmpi_0d(%cst_3, %cst_4) : (vector<i32>, vector<i32>) -> ()
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    call @create_mask_0d(%c0, %c1) : (index, index) -> ()
    %cst_5 = arith.constant dense<5.000000e+00> : vector<f32>
    call @reduce_add(%cst_5) : (vector<f32>) -> ()
    %cst_6 = arith.constant dense<4.000000e+00> : vector<f32>
    call @fma_0d(%cst_6) : (vector<f32>) -> ()
    %cst_7 = arith.constant dense<42> : vector<i32>
    %cst_8 = arith.constant dense<43> : vector<i32>
    call @transpose_0d(%cst_7) : (vector<i32>) -> ()
    call @shuffle_0d(%cst_7, %cst_8) : (vector<i32>, vector<i32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> (), sym_name = "extract_element_0d"}> ({
  ^bb0(%arg13: vector<f32>):
    %37 = "vector.extract"(%arg13) <{static_position = array<i64>}> : (vector<f32>) -> f32
    "vector.print"(%37) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, vector<f32>) -> vector<f32>, sym_name = "insert_element_0d"}> ({
  ^bb0(%arg11: f32, %arg12: vector<f32>):
    %36 = "vector.insert"(%arg11, %arg12) <{static_position = array<i64>}> : (f32, vector<f32>) -> vector<f32>
    "func.return"(%36) : (vector<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<f32>) -> (), sym_name = "print_vector_0d"}> ({
  ^bb0(%arg10: vector<f32>):
    "vector.print"(%arg10) <{punctuation = #vector.punctuation<newline>}> : (vector<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "broadcast_0d"}> ({
  ^bb0(%arg9: f32):
    %30 = "vector.broadcast"(%arg9) : (f32) -> vector<f32>
    "vector.print"(%30) <{punctuation = #vector.punctuation<newline>}> : (vector<f32>) -> ()
    %31 = "vector.broadcast"(%30) : (vector<f32>) -> vector<f32>
    "vector.print"(%31) <{punctuation = #vector.punctuation<newline>}> : (vector<f32>) -> ()
    %32 = "vector.broadcast"(%30) : (vector<f32>) -> vector<1xf32>
    "vector.print"(%32) <{punctuation = #vector.punctuation<newline>}> : (vector<1xf32>) -> ()
    %33 = "vector.broadcast"(%30) : (vector<f32>) -> vector<2xf32>
    "vector.print"(%33) <{punctuation = #vector.punctuation<newline>}> : (vector<2xf32>) -> ()
    %34 = "vector.broadcast"(%30) : (vector<f32>) -> vector<2x1xf32>
    "vector.print"(%34) <{punctuation = #vector.punctuation<newline>}> : (vector<2x1xf32>) -> ()
    %35 = "vector.broadcast"(%30) : (vector<f32>) -> vector<2x3xf32>
    "vector.print"(%35) <{punctuation = #vector.punctuation<newline>}> : (vector<2x3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "bitcast_0d"}> ({
    %24 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    %25 = "arith.constant"() <{value = dense<0> : vector<i32>}> : () -> vector<i32>
    %26 = "vector.insert"(%24, %25) <{static_position = array<i64>}> : (i32, vector<i32>) -> vector<i32>
    %27 = "vector.bitcast"(%26) : (vector<i32>) -> vector<f32>
    %28 = "vector.extract"(%27) <{static_position = array<i64>}> : (vector<f32>) -> f32
    %29 = "arith.bitcast"(%28) : (f32) -> i32
    "vector.print"(%29) <{punctuation = #vector.punctuation<newline>}> : (i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "constant_mask_0d"}> ({
    %22 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<i1>
    "vector.print"(%22) <{punctuation = #vector.punctuation<newline>}> : (vector<i1>) -> ()
    %23 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 1>}> : () -> vector<i1>
    "vector.print"(%23) <{punctuation = #vector.punctuation<newline>}> : (vector<i1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<i32>, vector<i32>) -> (), sym_name = "arith_cmpi_0d"}> ({
  ^bb0(%arg7: vector<i32>, %arg8: vector<i32>):
    %19 = "arith.cmpi"(%arg7, %arg8) <{predicate = 6 : i64}> : (vector<i32>, vector<i32>) -> vector<i1>
    "vector.print"(%19) <{punctuation = #vector.punctuation<newline>}> : (vector<i1>) -> ()
    %20 = "arith.cmpi"(%arg7, %arg8) <{predicate = 8 : i64}> : (vector<i32>, vector<i32>) -> vector<i1>
    "vector.print"(%20) <{punctuation = #vector.punctuation<newline>}> : (vector<i1>) -> ()
    %21 = "arith.cmpi"(%arg7, %arg8) <{predicate = 0 : i64}> : (vector<i32>, vector<i32>) -> vector<i1>
    "vector.print"(%21) <{punctuation = #vector.punctuation<newline>}> : (vector<i1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "create_mask_0d"}> ({
  ^bb0(%arg5: index, %arg6: index):
    %17 = "vector.create_mask"(%arg5) : (index) -> vector<i1>
    "vector.print"(%17) <{punctuation = #vector.punctuation<newline>}> : (vector<i1>) -> ()
    %18 = "vector.create_mask"(%arg6) : (index) -> vector<i1>
    "vector.print"(%18) <{punctuation = #vector.punctuation<newline>}> : (vector<i1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<f32>) -> (), sym_name = "reduce_add"}> ({
  ^bb0(%arg4: vector<f32>):
    %16 = "vector.reduction"(%arg4) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<add>}> : (vector<f32>) -> f32
    "vector.print"(%16) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<f32>) -> (), sym_name = "fma_0d"}> ({
  ^bb0(%arg3: vector<f32>):
    %15 = "vector.fma"(%arg3, %arg3, %arg3) : (vector<f32>, vector<f32>, vector<f32>) -> vector<f32>
    "vector.print"(%15) <{punctuation = #vector.punctuation<newline>}> : (vector<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<i32>) -> (), sym_name = "transpose_0d"}> ({
  ^bb0(%arg2: vector<i32>):
    %14 = "vector.transpose"(%arg2) <{permutation = array<i64>}> : (vector<i32>) -> vector<i32>
    "vector.print"(%14) <{punctuation = #vector.punctuation<newline>}> : (vector<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<i32>, vector<i32>) -> (), sym_name = "shuffle_0d"}> ({
  ^bb0(%arg0: vector<i32>, %arg1: vector<i32>):
    %13 = "vector.shuffle"(%arg0, %arg1) <{mask = array<i64: 0, 1, 0>}> : (vector<i32>, vector<i32>) -> vector<3xi32>
    "vector.print"(%13) <{punctuation = #vector.punctuation<newline>}> : (vector<3xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = dense<0.000000e+00> : vector<f32>}> : () -> vector<f32>
    %2 = "func.call"(%0, %1) <{callee = @insert_element_0d}> : (f32, vector<f32>) -> vector<f32>
    "func.call"(%2) <{callee = @extract_element_0d}> : (vector<f32>) -> ()
    %3 = "arith.constant"() <{value = dense<4.200000e+01> : vector<f32>}> : () -> vector<f32>
    "func.call"(%3) <{callee = @print_vector_0d}> : (vector<f32>) -> ()
    %4 = "arith.constant"() <{value = 4.200000e+01 : f32}> : () -> f32
    "func.call"(%4) <{callee = @broadcast_0d}> : (f32) -> ()
    "func.call"() <{callee = @bitcast_0d}> : () -> ()
    "func.call"() <{callee = @constant_mask_0d}> : () -> ()
    %5 = "arith.constant"() <{value = dense<42> : vector<i32>}> : () -> vector<i32>
    %6 = "arith.constant"() <{value = dense<4242> : vector<i32>}> : () -> vector<i32>
    "func.call"(%5, %6) <{callee = @arith_cmpi_0d}> : (vector<i32>, vector<i32>) -> ()
    %7 = "arith.constant"() <{value = 0 : index}> : () -> index
    %8 = "arith.constant"() <{value = 1 : index}> : () -> index
    "func.call"(%7, %8) <{callee = @create_mask_0d}> : (index, index) -> ()
    %9 = "arith.constant"() <{value = dense<5.000000e+00> : vector<f32>}> : () -> vector<f32>
    "func.call"(%9) <{callee = @reduce_add}> : (vector<f32>) -> ()
    %10 = "arith.constant"() <{value = dense<4.000000e+00> : vector<f32>}> : () -> vector<f32>
    "func.call"(%10) <{callee = @fma_0d}> : (vector<f32>) -> ()
    %11 = "arith.constant"() <{value = dense<42> : vector<i32>}> : () -> vector<i32>
    %12 = "arith.constant"() <{value = dense<43> : vector<i32>}> : () -> vector<i32>
    "func.call"(%11) <{callee = @transpose_0d}> : (vector<i32>) -> ()
    "func.call"(%11, %12) <{callee = @shuffle_0d}> : (vector<i32>, vector<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_1 {
            input: r#"#map = affine_map<(d0, d1)[s0] -> (d1 * s0 + d0)>

func.func @load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %0 = memref.load %memspacecast[%arg1] : memref<?xf32>
  memref.store %0, %memspacecast[%arg1] : memref<?xf32>
  return
}

func.func @load_store_unfoldable(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32, 2>
  %0 = memref.load %memspacecast[%arg1] : memref<?xf32, 2>
  memref.store %0, %memspacecast[%arg1] : memref<?xf32, 2>
  return
}

func.func @cast(%arg0: memref<2xf32, 1>, %arg1: memref<*xf32, 1>) -> (memref<*xf32>, memref<3x2xf32>) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<2xf32, 1> to memref<2xf32>
  %1 = memref.cast %memspacecast : memref<2xf32> to memref<*xf32>
  %memspacecast_1 = memref.memory_space_cast %arg1 : memref<*xf32, 1> to memref<*xf32>
  %2 = memref.cast %memspacecast_1 : memref<*xf32> to memref<3x2xf32>
  return %1, %2 : memref<*xf32>, memref<3x2xf32>
}

func.func @view(%arg0: memref<?xi8, 1>, %arg1: index, %arg2: index) -> memref<?x?xi8> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xi8, 1> to memref<?xi8>
  %c100 = arith.constant 100 : index
  %view = memref.view %memspacecast[%arg1][%arg2, %c100] : memref<?xi8> to memref<?x?xi8>
  return %view : memref<?x?xi8>
}

func.func @subview(%arg0: memref<?x?xf32, 1>, %arg1: index) -> memref<8x2xf32, strided<[?, 2], offset: ?>> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %subview = memref.subview %memspacecast[4, 2] [8, 2] [3, 2] : memref<?x?xf32> to memref<8x2xf32, strided<[?, 2], offset: ?>>
  return %subview : memref<8x2xf32, strided<[?, 2], offset: ?>>
}

func.func @reinterpret_cast(%arg0: memref<?xf32, 1>, %arg1: index) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %c0 = arith.constant 0 : index
  %c10 = arith.constant 10 : index
  %reinterpret_cast = memref.reinterpret_cast %memspacecast to offset: [%c0], sizes: [10, %c10], strides: [%c10, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
  return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
}

func.func @reshape(%arg0: memref<?x?xf32, 1>, %arg1: memref<1xindex>) -> memref<?xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<1xindex>) -> memref<?xf32>
  return %reshape : memref<?xf32>
}

func.func @reshape_unranked(%arg0: memref<?x?xf32, 1>, %arg1: memref<?xindex>) -> memref<*xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<?xindex>) -> memref<*xf32>
  return %reshape : memref<*xf32>
}

func.func @expand_shape(%arg0: memref<12xf32, 1>) -> memref<3x4xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<12xf32, 1> to memref<12xf32>
  %expand_shape = memref.expand_shape %memspacecast [[0, 1]] output_shape [3, 4] : memref<12xf32> into memref<3x4xf32>
  return %expand_shape : memref<3x4xf32>
}

func.func @collapse_shape(%arg0: memref<3x4xf32, 1>) -> memref<12xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<3x4xf32, 1> to memref<3x4xf32>
  %collapse_shape = memref.collapse_shape %memspacecast [[0, 1]] : memref<3x4xf32> into memref<12xf32>
  return %collapse_shape : memref<12xf32>
}

func.func @transpose(%arg0: memref<?x?xf32, 1>) -> memref<?x?xf32, #map> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
  %transpose = memref.transpose %memspacecast (d0, d1) -> (d1, d0) : memref<?x?xf32> to memref<?x?xf32, #map>
  return %transpose : memref<?x?xf32, #map>
}

func.func @atomic_rmw(%arg0: memref<?xf32, 1>, %arg1: index, %arg2: f32) -> f32 {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %0 = memref.atomic_rmw addf %arg2, %memspacecast[%arg1] : (f32, memref<?xf32>) -> f32
  return %0 : f32
}

func.func @assume_alignment(%arg0: memref<?xf32, 1>) -> memref<?xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %1 = memref.assume_alignment %memspacecast, 16 : memref<?xf32>
  return %1 : memref<?xf32>
}

func.func @op_with_cast_sequence(%arg0: memref<4x4xf32, 1>, %arg1: index, %arg2: f32) -> memref<16xf32> {
  %memspacecast = memref.memory_space_cast %arg0 : memref<4x4xf32, 1> to memref<4x4xf32>
  %c0 = arith.constant 0 : index
  %c4 = arith.constant 4 : index
  %expanded = memref.expand_shape %memspacecast [[0], [1, 2]] output_shape [4, 2, 2] : memref<4x4xf32> into memref<4x2x2xf32>
  %collapsed = memref.collapse_shape %expanded [[0, 1, 2]] : memref<4x2x2xf32> into memref<16xf32>
  %loaded = memref.load %collapsed[%c0] : memref<16xf32>
  %added = arith.addf %loaded, %arg2 : f32
  memref.store %added, %collapsed[%c0] : memref<16xf32>
  %atomic_result = memref.atomic_rmw addf %arg2, %collapsed[%c4] : (f32, memref<16xf32>) -> f32
  return %collapsed : memref<16xf32>
}

func.func @transfer_read_write(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %c0 = arith.constant 0.0 : f32
  %0 = vector.transfer_read %memspacecast[%arg1], %c0 : memref<?xf32>, vector<4xf32>
  vector.transfer_write %0, %memspacecast[%arg1] : vector<4xf32>, memref<?xf32>
  return
}

// NOTE: The operations disappear because they can get folded.
func.func @transfer_read_write_tensor(%arg0: tensor<?xf32>, %arg1: index) -> tensor<?xf32> {
  %c0 = arith.constant 0.0 : f32
  %0 = vector.transfer_read %arg0[%arg1], %c0 : tensor<?xf32>, vector<4xf32>
  %1 = vector.transfer_write %0, %arg0[%arg1] : vector<4xf32>, tensor<?xf32>
  return %1 : tensor<?xf32>
}

func.func @vector_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %0 = vector.load %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
  vector.store %0, %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
  return
}

func.func @masked_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %mask = arith.constant dense<[true, true, false, false]> : vector<4xi1>
  %passthrough = arith.constant dense<0.0> : vector<4xf32>
  %0 = vector.maskedload %memspacecast[%arg1], %mask, %passthrough : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
  vector.maskedstore %memspacecast[%arg1], %mask, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
  return
}

func.func @gather_scatter(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %c0 = arith.constant 0 : index
  %indices = arith.constant dense<[0, 1, 2, 3]> : vector<4xindex>
  %mask = arith.constant dense<true> : vector<4xi1>
  %passthrough = arith.constant dense<0.0> : vector<4xf32>
  %0 = vector.gather %memspacecast[%c0] [%indices], %mask, %passthrough : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32> into vector<4xf32>
  vector.scatter %memspacecast[%c0] [%indices], %mask, %0 : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32>
  return
}

func.func @expandload_compressstore(%arg0: memref<?xf32, 1>, %arg1: index) {
  %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
  %mask = arith.constant dense<[true, true, false, false]> : vector<4xi1>
  %passthrough = arith.constant dense<0.0> : vector<4xf32>
  %0 = vector.expandload %memspacecast[%arg1], %mask, %passthrough : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
  vector.compressstore %memspacecast[%arg1], %mask, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
  return
}
"#,
            custom: r#"#map = affine_map<(d0, d1)[s0] -> (d1 * s0 + d0)>
module {
  func.func @load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %0 = memref.load %memspacecast[%arg1] : memref<?xf32>
    memref.store %0, %memspacecast[%arg1] : memref<?xf32>
    return
  }
  func.func @load_store_unfoldable(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32, 2>
    %0 = memref.load %memspacecast[%arg1] : memref<?xf32, 2>
    memref.store %0, %memspacecast[%arg1] : memref<?xf32, 2>
    return
  }
  func.func @cast(%arg0: memref<2xf32, 1>, %arg1: memref<*xf32, 1>) -> (memref<*xf32>, memref<3x2xf32>) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<2xf32, 1> to memref<2xf32>
    %cast = memref.cast %memspacecast : memref<2xf32> to memref<*xf32>
    %memspacecast_0 = memref.memory_space_cast %arg1 : memref<*xf32, 1> to memref<*xf32>
    %cast_1 = memref.cast %memspacecast_0 : memref<*xf32> to memref<3x2xf32>
    return %cast, %cast_1 : memref<*xf32>, memref<3x2xf32>
  }
  func.func @view(%arg0: memref<?xi8, 1>, %arg1: index, %arg2: index) -> memref<?x?xi8> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xi8, 1> to memref<?xi8>
    %c100 = arith.constant 100 : index
    %view = memref.view %memspacecast[%arg1][%arg2, %c100] : memref<?xi8> to memref<?x?xi8>
    return %view : memref<?x?xi8>
  }
  func.func @subview(%arg0: memref<?x?xf32, 1>, %arg1: index) -> memref<8x2xf32, strided<[?, 2], offset: ?>> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %subview = memref.subview %memspacecast[4, 2] [8, 2] [3, 2] : memref<?x?xf32> to memref<8x2xf32, strided<[?, 2], offset: ?>>
    return %subview : memref<8x2xf32, strided<[?, 2], offset: ?>>
  }
  func.func @reinterpret_cast(%arg0: memref<?xf32, 1>, %arg1: index) -> memref<10x?xf32, strided<[?, 1], offset: ?>> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %c0 = arith.constant 0 : index
    %c10 = arith.constant 10 : index
    %reinterpret_cast = memref.reinterpret_cast %memspacecast to offset: [%c0], sizes: [10, %c10], strides: [%c10, 1] : memref<?xf32> to memref<10x?xf32, strided<[?, 1], offset: ?>>
    return %reinterpret_cast : memref<10x?xf32, strided<[?, 1], offset: ?>>
  }
  func.func @reshape(%arg0: memref<?x?xf32, 1>, %arg1: memref<1xindex>) -> memref<?xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<1xindex>) -> memref<?xf32>
    return %reshape : memref<?xf32>
  }
  func.func @reshape_unranked(%arg0: memref<?x?xf32, 1>, %arg1: memref<?xindex>) -> memref<*xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %reshape = memref.reshape %memspacecast(%arg1) : (memref<?x?xf32>, memref<?xindex>) -> memref<*xf32>
    return %reshape : memref<*xf32>
  }
  func.func @expand_shape(%arg0: memref<12xf32, 1>) -> memref<3x4xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<12xf32, 1> to memref<12xf32>
    %expand_shape = memref.expand_shape %memspacecast [[0, 1]] output_shape [3, 4] : memref<12xf32> into memref<3x4xf32>
    return %expand_shape : memref<3x4xf32>
  }
  func.func @collapse_shape(%arg0: memref<3x4xf32, 1>) -> memref<12xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<3x4xf32, 1> to memref<3x4xf32>
    %collapse_shape = memref.collapse_shape %memspacecast [[0, 1]] : memref<3x4xf32> into memref<12xf32>
    return %collapse_shape : memref<12xf32>
  }
  func.func @transpose(%arg0: memref<?x?xf32, 1>) -> memref<?x?xf32, #map> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?x?xf32, 1> to memref<?x?xf32>
    %transpose = memref.transpose %memspacecast (d0, d1) -> (d1, d0) : memref<?x?xf32> to memref<?x?xf32, #map>
    return %transpose : memref<?x?xf32, #map>
  }
  func.func @atomic_rmw(%arg0: memref<?xf32, 1>, %arg1: index, %arg2: f32) -> f32 {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %0 = memref.atomic_rmw addf %arg2, %memspacecast[%arg1] : (f32, memref<?xf32>) -> f32
    return %0 : f32
  }
  func.func @assume_alignment(%arg0: memref<?xf32, 1>) -> memref<?xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %assume_align = memref.assume_alignment %memspacecast, 16 : memref<?xf32>
    return %assume_align : memref<?xf32>
  }
  func.func @op_with_cast_sequence(%arg0: memref<4x4xf32, 1>, %arg1: index, %arg2: f32) -> memref<16xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<4x4xf32, 1> to memref<4x4xf32>
    %c0 = arith.constant 0 : index
    %c4 = arith.constant 4 : index
    %expand_shape = memref.expand_shape %memspacecast [[0], [1, 2]] output_shape [4, 2, 2] : memref<4x4xf32> into memref<4x2x2xf32>
    %collapse_shape = memref.collapse_shape %expand_shape [[0, 1, 2]] : memref<4x2x2xf32> into memref<16xf32>
    %0 = memref.load %collapse_shape[%c0] : memref<16xf32>
    %1 = arith.addf %0, %arg2 : f32
    memref.store %1, %collapse_shape[%c0] : memref<16xf32>
    %2 = memref.atomic_rmw addf %arg2, %collapse_shape[%c4] : (f32, memref<16xf32>) -> f32
    return %collapse_shape : memref<16xf32>
  }
  func.func @transfer_read_write(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %0 = vector.transfer_read %memspacecast[%arg1], %cst : memref<?xf32>, vector<4xf32>
    vector.transfer_write %0, %memspacecast[%arg1] : vector<4xf32>, memref<?xf32>
    return
  }
  func.func @transfer_read_write_tensor(%arg0: tensor<?xf32>, %arg1: index) -> tensor<?xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = vector.transfer_read %arg0[%arg1], %cst : tensor<?xf32>, vector<4xf32>
    %1 = vector.transfer_write %0, %arg0[%arg1] : vector<4xf32>, tensor<?xf32>
    return %1 : tensor<?xf32>
  }
  func.func @vector_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %0 = vector.load %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
    vector.store %0, %memspacecast[%arg1] : memref<?xf32>, vector<4xf32>
    return
  }
  func.func @masked_load_store(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %cst = arith.constant dense<[true, true, false, false]> : vector<4xi1>
    %cst_0 = arith.constant dense<0.000000e+00> : vector<4xf32>
    %0 = vector.maskedload %memspacecast[%arg1], %cst, %cst_0 : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
    vector.maskedstore %memspacecast[%arg1], %cst, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
    return
  }
  func.func @gather_scatter(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %c0 = arith.constant 0 : index
    %cst = arith.constant dense<[0, 1, 2, 3]> : vector<4xindex>
    %cst_0 = arith.constant dense<true> : vector<4xi1>
    %cst_1 = arith.constant dense<0.000000e+00> : vector<4xf32>
    %0 = vector.gather %memspacecast[%c0] [%cst], %cst_0, %cst_1 : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32> into vector<4xf32>
    vector.scatter %memspacecast[%c0] [%cst], %cst_0, %0 : memref<?xf32>, vector<4xindex>, vector<4xi1>, vector<4xf32>
    return
  }
  func.func @expandload_compressstore(%arg0: memref<?xf32, 1>, %arg1: index) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32, 1> to memref<?xf32>
    %cst = arith.constant dense<[true, true, false, false]> : vector<4xi1>
    %cst_0 = arith.constant dense<0.000000e+00> : vector<4xf32>
    %0 = vector.expandload %memspacecast[%arg1], %cst, %cst_0 : memref<?xf32>, vector<4xi1>, vector<4xf32> into vector<4xf32>
    vector.compressstore %memspacecast[%arg1], %cst, %0 : memref<?xf32>, vector<4xi1>, vector<4xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1)[s0] -> (d1 * s0 + d0)>
#map1 = affine_map<(d0, d1) -> (d1, d0)>
#map2 = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "load_store"}> ({
  ^bb0(%arg37: memref<?xf32, 1>, %arg38: index):
    %59 = "memref.memory_space_cast"(%arg37) : (memref<?xf32, 1>) -> memref<?xf32>
    %60 = "memref.load"(%59, %arg38) : (memref<?xf32>, index) -> f32
    "memref.store"(%60, %59, %arg38) : (f32, memref<?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "load_store_unfoldable"}> ({
  ^bb0(%arg35: memref<?xf32, 1>, %arg36: index):
    %57 = "memref.memory_space_cast"(%arg35) : (memref<?xf32, 1>) -> memref<?xf32, 2>
    %58 = "memref.load"(%57, %arg36) : (memref<?xf32, 2>, index) -> f32
    "memref.store"(%58, %57, %arg36) : (f32, memref<?xf32, 2>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<2xf32, 1>, memref<*xf32, 1>) -> (memref<*xf32>, memref<3x2xf32>), sym_name = "cast"}> ({
  ^bb0(%arg33: memref<2xf32, 1>, %arg34: memref<*xf32, 1>):
    %53 = "memref.memory_space_cast"(%arg33) : (memref<2xf32, 1>) -> memref<2xf32>
    %54 = "memref.cast"(%53) : (memref<2xf32>) -> memref<*xf32>
    %55 = "memref.memory_space_cast"(%arg34) : (memref<*xf32, 1>) -> memref<*xf32>
    %56 = "memref.cast"(%55) : (memref<*xf32>) -> memref<3x2xf32>
    "func.return"(%54, %56) : (memref<*xf32>, memref<3x2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi8, 1>, index, index) -> memref<?x?xi8>, sym_name = "view"}> ({
  ^bb0(%arg30: memref<?xi8, 1>, %arg31: index, %arg32: index):
    %50 = "memref.memory_space_cast"(%arg30) : (memref<?xi8, 1>) -> memref<?xi8>
    %51 = "arith.constant"() <{value = 100 : index}> : () -> index
    %52 = "memref.view"(%50, %arg31, %arg32, %51) : (memref<?xi8>, index, index, index) -> memref<?x?xi8>
    "func.return"(%52) : (memref<?x?xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>, index) -> memref<8x2xf32, strided<[?, 2], offset: ?>>, sym_name = "subview"}> ({
  ^bb0(%arg28: memref<?x?xf32, 1>, %arg29: index):
    %48 = "memref.memory_space_cast"(%arg28) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %49 = "memref.subview"(%48) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 4, 2>, static_sizes = array<i64: 8, 2>, static_strides = array<i64: 3, 2>}> : (memref<?x?xf32>) -> memref<8x2xf32, strided<[?, 2], offset: ?>>
    "func.return"(%49) : (memref<8x2xf32, strided<[?, 2], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>, sym_name = "reinterpret_cast"}> ({
  ^bb0(%arg26: memref<?xf32, 1>, %arg27: index):
    %44 = "memref.memory_space_cast"(%arg26) : (memref<?xf32, 1>) -> memref<?xf32>
    %45 = "arith.constant"() <{value = 0 : index}> : () -> index
    %46 = "arith.constant"() <{value = 10 : index}> : () -> index
    %47 = "memref.reinterpret_cast"(%44, %45, %46, %46) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 10, -9223372036854775808>, static_strides = array<i64: -9223372036854775808, 1>}> : (memref<?xf32>, index, index, index) -> memref<10x?xf32, strided<[?, 1], offset: ?>>
    "func.return"(%47) : (memref<10x?xf32, strided<[?, 1], offset: ?>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>, memref<1xindex>) -> memref<?xf32>, sym_name = "reshape"}> ({
  ^bb0(%arg24: memref<?x?xf32, 1>, %arg25: memref<1xindex>):
    %42 = "memref.memory_space_cast"(%arg24) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %43 = "memref.reshape"(%42, %arg25) : (memref<?x?xf32>, memref<1xindex>) -> memref<?xf32>
    "func.return"(%43) : (memref<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>, memref<?xindex>) -> memref<*xf32>, sym_name = "reshape_unranked"}> ({
  ^bb0(%arg22: memref<?x?xf32, 1>, %arg23: memref<?xindex>):
    %40 = "memref.memory_space_cast"(%arg22) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %41 = "memref.reshape"(%40, %arg23) : (memref<?x?xf32>, memref<?xindex>) -> memref<*xf32>
    "func.return"(%41) : (memref<*xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<12xf32, 1>) -> memref<3x4xf32>, sym_name = "expand_shape"}> ({
  ^bb0(%arg21: memref<12xf32, 1>):
    %38 = "memref.memory_space_cast"(%arg21) : (memref<12xf32, 1>) -> memref<12xf32>
    %39 = "memref.expand_shape"(%38) <{reassociation = [[0, 1]], static_output_shape = array<i64: 3, 4>}> : (memref<12xf32>) -> memref<3x4xf32>
    "func.return"(%39) : (memref<3x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<3x4xf32, 1>) -> memref<12xf32>, sym_name = "collapse_shape"}> ({
  ^bb0(%arg20: memref<3x4xf32, 1>):
    %36 = "memref.memory_space_cast"(%arg20) : (memref<3x4xf32, 1>) -> memref<3x4xf32>
    %37 = "memref.collapse_shape"(%36) <{reassociation = [[0, 1]]}> : (memref<3x4xf32>) -> memref<12xf32>
    "func.return"(%37) : (memref<12xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?x?xf32, 1>) -> memref<?x?xf32, #map>, sym_name = "transpose"}> ({
  ^bb0(%arg19: memref<?x?xf32, 1>):
    %34 = "memref.memory_space_cast"(%arg19) : (memref<?x?xf32, 1>) -> memref<?x?xf32>
    %35 = "memref.transpose"(%34) <{permutation = #map1}> : (memref<?x?xf32>) -> memref<?x?xf32, #map>
    "func.return"(%35) : (memref<?x?xf32, #map>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index, f32) -> f32, sym_name = "atomic_rmw"}> ({
  ^bb0(%arg16: memref<?xf32, 1>, %arg17: index, %arg18: f32):
    %32 = "memref.memory_space_cast"(%arg16) : (memref<?xf32, 1>) -> memref<?xf32>
    %33 = "memref.atomic_rmw"(%arg18, %32, %arg17) <{kind = 0 : i64}> : (f32, memref<?xf32>, index) -> f32
    "func.return"(%33) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>) -> memref<?xf32>, sym_name = "assume_alignment"}> ({
  ^bb0(%arg15: memref<?xf32, 1>):
    %30 = "memref.memory_space_cast"(%arg15) : (memref<?xf32, 1>) -> memref<?xf32>
    %31 = "memref.assume_alignment"(%30) <{alignment = 16 : i32}> : (memref<?xf32>) -> memref<?xf32>
    "func.return"(%31) : (memref<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xf32, 1>, index, f32) -> memref<16xf32>, sym_name = "op_with_cast_sequence"}> ({
  ^bb0(%arg12: memref<4x4xf32, 1>, %arg13: index, %arg14: f32):
    %22 = "memref.memory_space_cast"(%arg12) : (memref<4x4xf32, 1>) -> memref<4x4xf32>
    %23 = "arith.constant"() <{value = 0 : index}> : () -> index
    %24 = "arith.constant"() <{value = 4 : index}> : () -> index
    %25 = "memref.expand_shape"(%22) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 4, 2, 2>}> : (memref<4x4xf32>) -> memref<4x2x2xf32>
    %26 = "memref.collapse_shape"(%25) <{reassociation = [[0, 1, 2]]}> : (memref<4x2x2xf32>) -> memref<16xf32>
    %27 = "memref.load"(%26, %23) : (memref<16xf32>, index) -> f32
    %28 = "arith.addf"(%27, %arg14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "memref.store"(%28, %26, %23) : (f32, memref<16xf32>, index) -> ()
    %29 = "memref.atomic_rmw"(%arg14, %26, %24) <{kind = 0 : i64}> : (f32, memref<16xf32>, index) -> f32
    "func.return"(%26) : (memref<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "transfer_read_write"}> ({
  ^bb0(%arg10: memref<?xf32, 1>, %arg11: index):
    %19 = "memref.memory_space_cast"(%arg10) : (memref<?xf32, 1>) -> memref<?xf32>
    %20 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %21 = "vector.transfer_read"(%19, %arg11, %20) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (memref<?xf32>, index, f32) -> vector<4xf32>
    "vector.transfer_write"(%21, %19, %arg11) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (vector<4xf32>, memref<?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>, index) -> tensor<?xf32>, sym_name = "transfer_read_write_tensor"}> ({
  ^bb0(%arg8: tensor<?xf32>, %arg9: index):
    %16 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %17 = "vector.transfer_read"(%arg8, %arg9, %16) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (tensor<?xf32>, index, f32) -> vector<4xf32>
    %18 = "vector.transfer_write"(%17, %arg8, %arg9) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map2}> : (vector<4xf32>, tensor<?xf32>, index) -> tensor<?xf32>
    "func.return"(%18) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "vector_load_store"}> ({
  ^bb0(%arg6: memref<?xf32, 1>, %arg7: index):
    %14 = "memref.memory_space_cast"(%arg6) : (memref<?xf32, 1>) -> memref<?xf32>
    %15 = "vector.load"(%14, %arg7) : (memref<?xf32>, index) -> vector<4xf32>
    "vector.store"(%15, %14, %arg7) : (vector<4xf32>, memref<?xf32>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "masked_load_store"}> ({
  ^bb0(%arg4: memref<?xf32, 1>, %arg5: index):
    %10 = "memref.memory_space_cast"(%arg4) : (memref<?xf32, 1>) -> memref<?xf32>
    %11 = "arith.constant"() <{value = dense<[true, true, false, false]> : vector<4xi1>}> : () -> vector<4xi1>
    %12 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %13 = "vector.maskedload"(%10, %arg5, %11, %12) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "vector.maskedstore"(%10, %arg5, %11, %13) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "gather_scatter"}> ({
  ^bb0(%arg2: memref<?xf32, 1>, %arg3: index):
    %4 = "memref.memory_space_cast"(%arg2) : (memref<?xf32, 1>) -> memref<?xf32>
    %5 = "arith.constant"() <{value = 0 : index}> : () -> index
    %6 = "arith.constant"() <{value = dense<[0, 1, 2, 3]> : vector<4xindex>}> : () -> vector<4xindex>
    %7 = "arith.constant"() <{value = dense<true> : vector<4xi1>}> : () -> vector<4xi1>
    %8 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %9 = "vector.gather"(%4, %5, %6, %7, %8) : (memref<?xf32>, index, vector<4xindex>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "vector.scatter"(%4, %5, %6, %7, %9) : (memref<?xf32>, index, vector<4xindex>, vector<4xi1>, vector<4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32, 1>, index) -> (), sym_name = "expandload_compressstore"}> ({
  ^bb0(%arg0: memref<?xf32, 1>, %arg1: index):
    %0 = "memref.memory_space_cast"(%arg0) : (memref<?xf32, 1>) -> memref<?xf32>
    %1 = "arith.constant"() <{value = dense<[true, true, false, false]> : vector<4xi1>}> : () -> vector<4xi1>
    %2 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %3 = "vector.expandload"(%0, %arg1, %1, %2) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
    "vector.compressstore"(%0, %arg1, %1, %3) : (memref<?xf32>, index, vector<4xi1>, vector<4xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_2 {
            input: r#"// Note: To run this test, your CPU must support SVE

// VLA memcopy
func.func @kernel_copy(%src : memref<?xi64>, %dst : memref<?xi64>, %size : index) {
  %c0 = arith.constant 0 : index
  %c2 = arith.constant 2 : index
  %vs = vector.vscale
  %step = arith.muli %c2, %vs : index
  scf.for %i0 = %c0 to %size step %step {
    %0 = vector.load %src[%i0] : memref<?xi64>, vector<[2]xi64>
    vector.store %0, %dst[%i0] : memref<?xi64>, vector<[2]xi64>
  }

  return
}

// VLA multiply and add
func.func @kernel_muladd(%a : memref<?xi64>,
                    %b : memref<?xi64>,
                    %c : memref<?xi64>,
                    %size : index) {
  %c0 = arith.constant 0 : index
  %c2 = arith.constant 2 : index
  %vs = vector.vscale
  %step = arith.muli %c2, %vs : index
  scf.for %i0 = %c0 to %size step %step {
    %0 = vector.load %a[%i0] : memref<?xi64>, vector<[2]xi64>
    %1 = vector.load %b[%i0] : memref<?xi64>, vector<[2]xi64>
    %2 = vector.load %c[%i0] : memref<?xi64>, vector<[2]xi64>
    %3 = arith.muli %0, %1 : vector<[2]xi64>
    %4 = arith.addi %3, %2 : vector<[2]xi64>
    vector.store %4, %c[%i0] : memref<?xi64>, vector<[2]xi64>
  }
  return
}

// SVE-based absolute difference
func.func @kernel_absdiff(%a : memref<?xi64>,
                     %b : memref<?xi64>,
                     %c : memref<?xi64>,
                     %size : index) {
  %c0 = arith.constant 0 : index
  %c2 = arith.constant 2 : index
  %vs = vector.vscale
  %step = arith.muli %c2, %vs : index
  scf.for %i0 = %c0 to %size step %step {
    %0 = vector.load %a[%i0] : memref<?xi64>, vector<[2]xi64>
    %1 = vector.load %b[%i0] : memref<?xi64>, vector<[2]xi64>
    %agb = arith.cmpi sge, %0, %1 : vector<[2]xi64>
    %bga = arith.cmpi slt, %0, %1 : vector<[2]xi64>
    %10 = arm_sve.masked.subi %agb, %0, %1 : vector<[2]xi1>,
                                             vector<[2]xi64>
    %01 = arm_sve.masked.subi %bga, %1, %0 : vector<[2]xi1>,
                                             vector<[2]xi64>
    vector.maskedstore %c[%i0], %agb, %10 : memref<?xi64>,
                                            vector<[2]xi1>,
                                            vector<[2]xi64>
    vector.maskedstore %c[%i0], %bga, %01 : memref<?xi64>,
                                            vector<[2]xi1>,
                                            vector<[2]xi64>
  }
  return
}

// VLA unknown bounds vector addition
func.func @kernel_addition(%a : memref<?xf32>,
                      %b : memref<?xf32>,
                      %c : memref<?xf32>,
                      %N : index) {
  %c0 = arith.constant 0 : index
  %c4 = arith.constant 2 : index
  %v0f = arith.constant dense<0.0> : vector<[4]xf32>
  %vs = vector.vscale
  %s = arith.muli %c4, %vs : index
  scf.for %i0 = %c0 to %N step %s {
    %sub = affine.min affine_map<(d0, d1)[s0] -> (s0, d0 - d1)>(%N, %i0)[%s]
    %mask = vector.create_mask %sub : vector<[4]xi1>
    %la = vector.maskedload %a[%i0], %mask, %v0f : memref<?xf32>, vector<[4]xi1>, vector<[4]xf32> into vector<[4]xf32>
    %lb = vector.maskedload %b[%i0], %mask, %v0f : memref<?xf32>, vector<[4]xi1>, vector<[4]xf32> into vector<[4]xf32>
    %lc = arith.addf %la, %lb : vector<[4]xf32>
    vector.maskedstore %c[%i0], %mask, %lc : memref<?xf32>, vector<[4]xi1>, vector<[4]xf32>
  }
  return
}

func.func @entry() {
  %i0 = arith.constant 0: i64
  %i1 = arith.constant 1: i64
  %f0 = arith.constant 0.0: f32
  %c0 = arith.constant 0: index
  %c1 = arith.constant 1: index
  %c2 = arith.constant 2: index
  %c4 = arith.constant 4: index
  %c8 = arith.constant 8: index
  %c32 = arith.constant 32: index
  %c33 = arith.constant 33: index
  %c-1 = arith.constant -1.0 : f32

  // Set up memory.
  %a = memref.alloc()      : memref<32xi64>
  %a_copy = memref.alloc() : memref<32xi64>
  %b = memref.alloc()      : memref<32xi64>
  %c = memref.alloc()      : memref<32xi64>
  %d = memref.alloc()      : memref<32xi64>
  %e = memref.alloc()      : memref<33xf32>
  %f = memref.alloc()      : memref<33xf32>
  %g = memref.alloc()      : memref<36xf32>

  %a_data = arith.constant dense<[1 , 2,  3 , 4 , 5,  6,  7,  8,
                                9, 10, 11, 12, 13, 14, 15, 16,
                                17, 18, 19, 20, 21, 22, 23, 24,
                                25, 26, 27, 28, 29, 30, 31, 32]> : vector<32xi64>
  vector.transfer_write %a_data, %a[%c0] : vector<32xi64>, memref<32xi64>
  %b_data = arith.constant dense<[33, 34, 35, 36, 37, 38, 39, 40,
                                41, 42, 43, 44, 45, 46, 47, 48,
                                49, 50, 51, 52, 53, 54, 55, 56,
                                57, 58, 59, 60, 61, 62, 63, 64]> : vector<32xi64>
  vector.transfer_write %b_data, %b[%c0] : vector<32xi64>, memref<32xi64>
  %d_data = arith.constant dense<[-9, 76, -7, 78, -5, 80, -3, 82,
                                -1, 84, 1, 86, 3, 88, 5, 90,
                                7, 92, 9, 94, 11, 96, 13, 98,
                                15, 100, 17, 102, 19, 104, 21, 106]> : vector<32xi64>
  vector.transfer_write %d_data, %d[%c0] : vector<32xi64>, memref<32xi64>
  %zero_data = vector.broadcast %i0 : i64 to vector<32xi64>
  vector.transfer_write %zero_data, %a_copy[%c0] : vector<32xi64>, memref<32xi64>
  %one_data = vector.broadcast %i1 : i64 to vector<32xi64>
  vector.transfer_write %one_data, %c[%c0] : vector<32xi64>, memref<32xi64>

  %e_data = arith.constant dense<[1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5,
                                9.5, 10.5, 11.5, 12.5, 13.5, 14.5, 15.5, 16.5,
                                17.5, 18.5, 19.5, 20.5, 21.5, 22.5, 23.5, 24.5,
                                25.5, 26.5, 27.5, 28.5, 29.5, 30.5, 31.5, 32.5,
                                33.5]> : vector<33xf32>
  vector.transfer_write %e_data, %e[%c0] : vector<33xf32>, memref<33xf32>
  %f_data = arith.constant dense<[40.5, 39.5, 38.5, 37.5, 36.5, 35.5, 34.5, 33.5,
                                32.5, 31.5, 30.5, 29.5, 28.5, 27.5, 26.5, 25.5,
                                24.5, 23.5, 22.5, 21.5, 20.5, 19.5, 18.5, 17.5,
                                16.5, 15.5, 14.5, 13.5, 12.5, 11.5, 10.5, 9.5,
                                8.5]> : vector<33xf32>
  vector.transfer_write %f_data, %f[%c0] : vector<33xf32>, memref<33xf32>
  %minus1_data = vector.broadcast %c-1 : f32 to vector<36xf32>
  vector.transfer_write %minus1_data, %g[%c0] : vector<36xf32>, memref<36xf32>

  // Call kernel.
  %0 = memref.cast %a : memref<32xi64> to memref<?xi64>
  %1 = memref.cast %a_copy : memref<32xi64> to memref<?xi64>
  call @kernel_copy(%0, %1, %c32) : (memref<?xi64>, memref<?xi64>, index) -> ()

  // Print and verify.
  //
  scf.for %i = %c0 to %c32 step %c4 {
    %cv = vector.transfer_read %a_copy[%i], %i0: memref<32xi64>, vector<4xi64>
    vector.print %cv : vector<4xi64>
  }

  %2 = memref.cast %a : memref<32xi64> to memref<?xi64>
  %3 = memref.cast %b : memref<32xi64> to memref<?xi64>
  %4 = memref.cast %c : memref<32xi64> to memref<?xi64>
  call @kernel_muladd(%2, %3, %4, %c32) : (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> ()

  scf.for %i = %c0 to %c32 step %c4 {
    %macv = vector.transfer_read %c[%i], %i0: memref<32xi64>, vector<4xi64>
    vector.print %macv : vector<4xi64>
  }

  %5 = memref.cast %b : memref<32xi64> to memref<?xi64>
  %6 = memref.cast %d : memref<32xi64> to memref<?xi64>
  %7 = memref.cast %c : memref<32xi64> to memref<?xi64>
  call @kernel_absdiff(%5, %6, %7, %c32) : (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> ()

  scf.for %i = %c0 to %c32 step %c4 {
    %abdv = vector.transfer_read %c[%i], %i0: memref<32xi64>, vector<4xi64>
    vector.print %abdv : vector<4xi64>
  }

  %ee = memref.cast %e : memref<33xf32> to memref<?xf32>
  %ff = memref.cast %f : memref<33xf32> to memref<?xf32>
  %gg = memref.cast %g : memref<36xf32> to memref<?xf32>
  call @kernel_addition(%ee, %ff, %gg, %c33) : (memref<?xf32>, memref<?xf32>, memref<?xf32>, index) -> ()

  scf.for %i = %c0 to %c32 step %c8 {
    %addv = vector.transfer_read %g[%i], %f0: memref<36xf32>, vector<8xf32>
    vector.print %addv : vector<8xf32>
  }
  %remv = vector.transfer_read %g[%c32], %f0: memref<36xf32>, vector<4xf32>
  vector.print %remv : vector<4xf32>

  // Release resources.
  memref.dealloc %a      : memref<32xi64>
  memref.dealloc %a_copy : memref<32xi64>
  memref.dealloc %b      : memref<32xi64>
  memref.dealloc %c      : memref<32xi64>
  memref.dealloc %d      : memref<32xi64>
  memref.dealloc %e      : memref<33xf32>
  memref.dealloc %f      : memref<33xf32>
  memref.dealloc %g      : memref<36xf32>

  return
}
"#,
            custom: r#"#map = affine_map<(d0, d1)[s0] -> (s0, d0 - d1)>
module {
  func.func @kernel_copy(%arg0: memref<?xi64>, %arg1: memref<?xi64>, %arg2: index) {
    %c0 = arith.constant 0 : index
    %c2 = arith.constant 2 : index
    %vscale = vector.vscale
    %c2_vscale = arith.muli %c2, %vscale : index
    scf.for %arg3 = %c0 to %arg2 step %c2_vscale {
      %0 = vector.load %arg0[%arg3] : memref<?xi64>, vector<[2]xi64>
      vector.store %0, %arg1[%arg3] : memref<?xi64>, vector<[2]xi64>
    }
    return
  }
  func.func @kernel_muladd(%arg0: memref<?xi64>, %arg1: memref<?xi64>, %arg2: memref<?xi64>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %c2 = arith.constant 2 : index
    %vscale = vector.vscale
    %c2_vscale = arith.muli %c2, %vscale : index
    scf.for %arg4 = %c0 to %arg3 step %c2_vscale {
      %0 = vector.load %arg0[%arg4] : memref<?xi64>, vector<[2]xi64>
      %1 = vector.load %arg1[%arg4] : memref<?xi64>, vector<[2]xi64>
      %2 = vector.load %arg2[%arg4] : memref<?xi64>, vector<[2]xi64>
      %3 = arith.muli %0, %1 : vector<[2]xi64>
      %4 = arith.addi %3, %2 : vector<[2]xi64>
      vector.store %4, %arg2[%arg4] : memref<?xi64>, vector<[2]xi64>
    }
    return
  }
  func.func @kernel_absdiff(%arg0: memref<?xi64>, %arg1: memref<?xi64>, %arg2: memref<?xi64>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %c2 = arith.constant 2 : index
    %vscale = vector.vscale
    %c2_vscale = arith.muli %c2, %vscale : index
    scf.for %arg4 = %c0 to %arg3 step %c2_vscale {
      %0 = vector.load %arg0[%arg4] : memref<?xi64>, vector<[2]xi64>
      %1 = vector.load %arg1[%arg4] : memref<?xi64>, vector<[2]xi64>
      %2 = arith.cmpi sge, %0, %1 : vector<[2]xi64>
      %3 = arith.cmpi slt, %0, %1 : vector<[2]xi64>
      %4 = arm_sve.masked.subi %2, %0, %1 : vector<[2]xi1>, vector<[2]xi64>
      %5 = arm_sve.masked.subi %3, %1, %0 : vector<[2]xi1>, vector<[2]xi64>
      vector.maskedstore %arg2[%arg4], %2, %4 : memref<?xi64>, vector<[2]xi1>, vector<[2]xi64>
      vector.maskedstore %arg2[%arg4], %3, %5 : memref<?xi64>, vector<[2]xi1>, vector<[2]xi64>
    }
    return
  }
  func.func @kernel_addition(%arg0: memref<?xf32>, %arg1: memref<?xf32>, %arg2: memref<?xf32>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %c2 = arith.constant 2 : index
    %cst = arith.constant dense<0.000000e+00> : vector<[4]xf32>
    %vscale = vector.vscale
    %c2_vscale = arith.muli %c2, %vscale : index
    scf.for %arg4 = %c0 to %arg3 step %c2_vscale {
      %0 = affine.min #map(%arg3, %arg4)[%c2_vscale]
      %1 = vector.create_mask %0 : vector<[4]xi1>
      %2 = vector.maskedload %arg0[%arg4], %1, %cst : memref<?xf32>, vector<[4]xi1>, vector<[4]xf32> into vector<[4]xf32>
      %3 = vector.maskedload %arg1[%arg4], %1, %cst : memref<?xf32>, vector<[4]xi1>, vector<[4]xf32> into vector<[4]xf32>
      %4 = arith.addf %2, %3 : vector<[4]xf32>
      vector.maskedstore %arg2[%arg4], %1, %4 : memref<?xf32>, vector<[4]xi1>, vector<[4]xf32>
    }
    return
  }
  func.func @entry() {
    %c0_i64 = arith.constant 0 : i64
    %c1_i64 = arith.constant 1 : i64
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c4 = arith.constant 4 : index
    %c8 = arith.constant 8 : index
    %c32 = arith.constant 32 : index
    %c33 = arith.constant 33 : index
    %cst_0 = arith.constant -1.000000e+00 : f32
    %alloc = memref.alloc() : memref<32xi64>
    %alloc_1 = memref.alloc() : memref<32xi64>
    %alloc_2 = memref.alloc() : memref<32xi64>
    %alloc_3 = memref.alloc() : memref<32xi64>
    %alloc_4 = memref.alloc() : memref<32xi64>
    %alloc_5 = memref.alloc() : memref<33xf32>
    %alloc_6 = memref.alloc() : memref<33xf32>
    %alloc_7 = memref.alloc() : memref<36xf32>
    %cst_8 = arith.constant dense<[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]> : vector<32xi64>
    vector.transfer_write %cst_8, %alloc[%c0] : vector<32xi64>, memref<32xi64>
    %cst_9 = arith.constant dense<[33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64]> : vector<32xi64>
    vector.transfer_write %cst_9, %alloc_2[%c0] : vector<32xi64>, memref<32xi64>
    %cst_10 = arith.constant dense<[-9, 76, -7, 78, -5, 80, -3, 82, -1, 84, 1, 86, 3, 88, 5, 90, 7, 92, 9, 94, 11, 96, 13, 98, 15, 100, 17, 102, 19, 104, 21, 106]> : vector<32xi64>
    vector.transfer_write %cst_10, %alloc_4[%c0] : vector<32xi64>, memref<32xi64>
    %0 = vector.broadcast %c0_i64 : i64 to vector<32xi64>
    vector.transfer_write %0, %alloc_1[%c0] : vector<32xi64>, memref<32xi64>
    %1 = vector.broadcast %c1_i64 : i64 to vector<32xi64>
    vector.transfer_write %1, %alloc_3[%c0] : vector<32xi64>, memref<32xi64>
    %cst_11 = arith.constant dense<[1.500000e+00, 2.500000e+00, 3.500000e+00, 4.500000e+00, 5.500000e+00, 6.500000e+00, 7.500000e+00, 8.500000e+00, 9.500000e+00, 1.050000e+01, 1.150000e+01, 1.250000e+01, 1.350000e+01, 1.450000e+01, 1.550000e+01, 1.650000e+01, 1.750000e+01, 1.850000e+01, 1.950000e+01, 2.050000e+01, 2.150000e+01, 2.250000e+01, 2.350000e+01, 2.450000e+01, 2.550000e+01, 2.650000e+01, 2.750000e+01, 2.850000e+01, 2.950000e+01, 3.050000e+01, 3.150000e+01, 3.250000e+01, 3.350000e+01]> : vector<33xf32>
    vector.transfer_write %cst_11, %alloc_5[%c0] : vector<33xf32>, memref<33xf32>
    %cst_12 = arith.constant dense<[4.050000e+01, 3.950000e+01, 3.850000e+01, 3.750000e+01, 3.650000e+01, 3.550000e+01, 3.450000e+01, 3.350000e+01, 3.250000e+01, 3.150000e+01, 3.050000e+01, 2.950000e+01, 2.850000e+01, 2.750000e+01, 2.650000e+01, 2.550000e+01, 2.450000e+01, 2.350000e+01, 2.250000e+01, 2.150000e+01, 2.050000e+01, 1.950000e+01, 1.850000e+01, 1.750000e+01, 1.650000e+01, 1.550000e+01, 1.450000e+01, 1.350000e+01, 1.250000e+01, 1.150000e+01, 1.050000e+01, 9.500000e+00, 8.500000e+00]> : vector<33xf32>
    vector.transfer_write %cst_12, %alloc_6[%c0] : vector<33xf32>, memref<33xf32>
    %2 = vector.broadcast %cst_0 : f32 to vector<36xf32>
    vector.transfer_write %2, %alloc_7[%c0] : vector<36xf32>, memref<36xf32>
    %cast = memref.cast %alloc : memref<32xi64> to memref<?xi64>
    %cast_13 = memref.cast %alloc_1 : memref<32xi64> to memref<?xi64>
    call @kernel_copy(%cast, %cast_13, %c32) : (memref<?xi64>, memref<?xi64>, index) -> ()
    scf.for %arg0 = %c0 to %c32 step %c4 {
      %4 = vector.transfer_read %alloc_1[%arg0], %c0_i64 : memref<32xi64>, vector<4xi64>
      vector.print %4 : vector<4xi64>
    }
    %cast_14 = memref.cast %alloc : memref<32xi64> to memref<?xi64>
    %cast_15 = memref.cast %alloc_2 : memref<32xi64> to memref<?xi64>
    %cast_16 = memref.cast %alloc_3 : memref<32xi64> to memref<?xi64>
    call @kernel_muladd(%cast_14, %cast_15, %cast_16, %c32) : (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> ()
    scf.for %arg0 = %c0 to %c32 step %c4 {
      %4 = vector.transfer_read %alloc_3[%arg0], %c0_i64 : memref<32xi64>, vector<4xi64>
      vector.print %4 : vector<4xi64>
    }
    %cast_17 = memref.cast %alloc_2 : memref<32xi64> to memref<?xi64>
    %cast_18 = memref.cast %alloc_4 : memref<32xi64> to memref<?xi64>
    %cast_19 = memref.cast %alloc_3 : memref<32xi64> to memref<?xi64>
    call @kernel_absdiff(%cast_17, %cast_18, %cast_19, %c32) : (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> ()
    scf.for %arg0 = %c0 to %c32 step %c4 {
      %4 = vector.transfer_read %alloc_3[%arg0], %c0_i64 : memref<32xi64>, vector<4xi64>
      vector.print %4 : vector<4xi64>
    }
    %cast_20 = memref.cast %alloc_5 : memref<33xf32> to memref<?xf32>
    %cast_21 = memref.cast %alloc_6 : memref<33xf32> to memref<?xf32>
    %cast_22 = memref.cast %alloc_7 : memref<36xf32> to memref<?xf32>
    call @kernel_addition(%cast_20, %cast_21, %cast_22, %c33) : (memref<?xf32>, memref<?xf32>, memref<?xf32>, index) -> ()
    scf.for %arg0 = %c0 to %c32 step %c8 {
      %4 = vector.transfer_read %alloc_7[%arg0], %cst : memref<36xf32>, vector<8xf32>
      vector.print %4 : vector<8xf32>
    }
    %3 = vector.transfer_read %alloc_7[%c32], %cst : memref<36xf32>, vector<4xf32>
    vector.print %3 : vector<4xf32>
    memref.dealloc %alloc : memref<32xi64>
    memref.dealloc %alloc_1 : memref<32xi64>
    memref.dealloc %alloc_2 : memref<32xi64>
    memref.dealloc %alloc_3 : memref<32xi64>
    memref.dealloc %alloc_4 : memref<32xi64>
    memref.dealloc %alloc_5 : memref<33xf32>
    memref.dealloc %alloc_6 : memref<33xf32>
    memref.dealloc %alloc_7 : memref<36xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1)[s0] -> (s0, d0 - d1)>
#map1 = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi64>, memref<?xi64>, index) -> (), sym_name = "kernel_copy"}> ({
  ^bb0(%arg19: memref<?xi64>, %arg20: memref<?xi64>, %arg21: index):
    %72 = "arith.constant"() <{value = 0 : index}> : () -> index
    %73 = "arith.constant"() <{value = 2 : index}> : () -> index
    %74 = "vector.vscale"() : () -> index
    %75 = "arith.muli"(%73, %74) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "scf.for"(%72, %arg21, %75) ({
    ^bb0(%arg22: index):
      %76 = "vector.load"(%arg19, %arg22) : (memref<?xi64>, index) -> vector<[2]xi64>
      "vector.store"(%76, %arg20, %arg22) : (vector<[2]xi64>, memref<?xi64>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> (), sym_name = "kernel_muladd"}> ({
  ^bb0(%arg14: memref<?xi64>, %arg15: memref<?xi64>, %arg16: memref<?xi64>, %arg17: index):
    %63 = "arith.constant"() <{value = 0 : index}> : () -> index
    %64 = "arith.constant"() <{value = 2 : index}> : () -> index
    %65 = "vector.vscale"() : () -> index
    %66 = "arith.muli"(%64, %65) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "scf.for"(%63, %arg17, %66) ({
    ^bb0(%arg18: index):
      %67 = "vector.load"(%arg14, %arg18) : (memref<?xi64>, index) -> vector<[2]xi64>
      %68 = "vector.load"(%arg15, %arg18) : (memref<?xi64>, index) -> vector<[2]xi64>
      %69 = "vector.load"(%arg16, %arg18) : (memref<?xi64>, index) -> vector<[2]xi64>
      %70 = "arith.muli"(%67, %68) <{overflowFlags = #arith.overflow<none>}> : (vector<[2]xi64>, vector<[2]xi64>) -> vector<[2]xi64>
      %71 = "arith.addi"(%70, %69) <{overflowFlags = #arith.overflow<none>}> : (vector<[2]xi64>, vector<[2]xi64>) -> vector<[2]xi64>
      "vector.store"(%71, %arg16, %arg18) : (vector<[2]xi64>, memref<?xi64>, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> (), sym_name = "kernel_absdiff"}> ({
  ^bb0(%arg9: memref<?xi64>, %arg10: memref<?xi64>, %arg11: memref<?xi64>, %arg12: index):
    %53 = "arith.constant"() <{value = 0 : index}> : () -> index
    %54 = "arith.constant"() <{value = 2 : index}> : () -> index
    %55 = "vector.vscale"() : () -> index
    %56 = "arith.muli"(%54, %55) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "scf.for"(%53, %arg12, %56) ({
    ^bb0(%arg13: index):
      %57 = "vector.load"(%arg9, %arg13) : (memref<?xi64>, index) -> vector<[2]xi64>
      %58 = "vector.load"(%arg10, %arg13) : (memref<?xi64>, index) -> vector<[2]xi64>
      %59 = "arith.cmpi"(%57, %58) <{predicate = 5 : i64}> : (vector<[2]xi64>, vector<[2]xi64>) -> vector<[2]xi1>
      %60 = "arith.cmpi"(%57, %58) <{predicate = 2 : i64}> : (vector<[2]xi64>, vector<[2]xi64>) -> vector<[2]xi1>
      %61 = "arm_sve.masked.subi"(%59, %57, %58) : (vector<[2]xi1>, vector<[2]xi64>, vector<[2]xi64>) -> vector<[2]xi64>
      %62 = "arm_sve.masked.subi"(%60, %58, %57) : (vector<[2]xi1>, vector<[2]xi64>, vector<[2]xi64>) -> vector<[2]xi64>
      "vector.maskedstore"(%arg11, %arg13, %59, %61) : (memref<?xi64>, index, vector<[2]xi1>, vector<[2]xi64>) -> ()
      "vector.maskedstore"(%arg11, %arg13, %60, %62) : (memref<?xi64>, index, vector<[2]xi1>, vector<[2]xi64>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, memref<?xf32>, memref<?xf32>, index) -> (), sym_name = "kernel_addition"}> ({
  ^bb0(%arg4: memref<?xf32>, %arg5: memref<?xf32>, %arg6: memref<?xf32>, %arg7: index):
    %43 = "arith.constant"() <{value = 0 : index}> : () -> index
    %44 = "arith.constant"() <{value = 2 : index}> : () -> index
    %45 = "arith.constant"() <{value = dense<0.000000e+00> : vector<[4]xf32>}> : () -> vector<[4]xf32>
    %46 = "vector.vscale"() : () -> index
    %47 = "arith.muli"(%44, %46) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "scf.for"(%43, %arg7, %47) ({
    ^bb0(%arg8: index):
      %48 = "affine.min"(%arg7, %arg8, %47) <{map = #map}> : (index, index, index) -> index
      %49 = "vector.create_mask"(%48) : (index) -> vector<[4]xi1>
      %50 = "vector.maskedload"(%arg4, %arg8, %49, %45) : (memref<?xf32>, index, vector<[4]xi1>, vector<[4]xf32>) -> vector<[4]xf32>
      %51 = "vector.maskedload"(%arg5, %arg8, %49, %45) : (memref<?xf32>, index, vector<[4]xi1>, vector<[4]xf32>) -> vector<[4]xf32>
      %52 = "arith.addf"(%50, %51) <{fastmath = #arith.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
      "vector.maskedstore"(%arg6, %arg8, %49, %52) : (memref<?xf32>, index, vector<[4]xi1>, vector<[4]xf32>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 1 : index}> : () -> index
    %5 = "arith.constant"() <{value = 2 : index}> : () -> index
    %6 = "arith.constant"() <{value = 4 : index}> : () -> index
    %7 = "arith.constant"() <{value = 8 : index}> : () -> index
    %8 = "arith.constant"() <{value = 32 : index}> : () -> index
    %9 = "arith.constant"() <{value = 33 : index}> : () -> index
    %10 = "arith.constant"() <{value = -1.000000e+00 : f32}> : () -> f32
    %11 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32xi64>
    %12 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32xi64>
    %13 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32xi64>
    %14 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32xi64>
    %15 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<32xi64>
    %16 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<33xf32>
    %17 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<33xf32>
    %18 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<36xf32>
    %19 = "arith.constant"() <{value = dense<[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]> : vector<32xi64>}> : () -> vector<32xi64>
    "vector.transfer_write"(%19, %11, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<32xi64>, memref<32xi64>, index) -> ()
    %20 = "arith.constant"() <{value = dense<[33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64]> : vector<32xi64>}> : () -> vector<32xi64>
    "vector.transfer_write"(%20, %13, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<32xi64>, memref<32xi64>, index) -> ()
    %21 = "arith.constant"() <{value = dense<[-9, 76, -7, 78, -5, 80, -3, 82, -1, 84, 1, 86, 3, 88, 5, 90, 7, 92, 9, 94, 11, 96, 13, 98, 15, 100, 17, 102, 19, 104, 21, 106]> : vector<32xi64>}> : () -> vector<32xi64>
    "vector.transfer_write"(%21, %15, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<32xi64>, memref<32xi64>, index) -> ()
    %22 = "vector.broadcast"(%0) : (i64) -> vector<32xi64>
    "vector.transfer_write"(%22, %12, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<32xi64>, memref<32xi64>, index) -> ()
    %23 = "vector.broadcast"(%1) : (i64) -> vector<32xi64>
    "vector.transfer_write"(%23, %14, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<32xi64>, memref<32xi64>, index) -> ()
    %24 = "arith.constant"() <{value = dense<[1.500000e+00, 2.500000e+00, 3.500000e+00, 4.500000e+00, 5.500000e+00, 6.500000e+00, 7.500000e+00, 8.500000e+00, 9.500000e+00, 1.050000e+01, 1.150000e+01, 1.250000e+01, 1.350000e+01, 1.450000e+01, 1.550000e+01, 1.650000e+01, 1.750000e+01, 1.850000e+01, 1.950000e+01, 2.050000e+01, 2.150000e+01, 2.250000e+01, 2.350000e+01, 2.450000e+01, 2.550000e+01, 2.650000e+01, 2.750000e+01, 2.850000e+01, 2.950000e+01, 3.050000e+01, 3.150000e+01, 3.250000e+01, 3.350000e+01]> : vector<33xf32>}> : () -> vector<33xf32>
    "vector.transfer_write"(%24, %16, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<33xf32>, memref<33xf32>, index) -> ()
    %25 = "arith.constant"() <{value = dense<[4.050000e+01, 3.950000e+01, 3.850000e+01, 3.750000e+01, 3.650000e+01, 3.550000e+01, 3.450000e+01, 3.350000e+01, 3.250000e+01, 3.150000e+01, 3.050000e+01, 2.950000e+01, 2.850000e+01, 2.750000e+01, 2.650000e+01, 2.550000e+01, 2.450000e+01, 2.350000e+01, 2.250000e+01, 2.150000e+01, 2.050000e+01, 1.950000e+01, 1.850000e+01, 1.750000e+01, 1.650000e+01, 1.550000e+01, 1.450000e+01, 1.350000e+01, 1.250000e+01, 1.150000e+01, 1.050000e+01, 9.500000e+00, 8.500000e+00]> : vector<33xf32>}> : () -> vector<33xf32>
    "vector.transfer_write"(%25, %17, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<33xf32>, memref<33xf32>, index) -> ()
    %26 = "vector.broadcast"(%10) : (f32) -> vector<36xf32>
    "vector.transfer_write"(%26, %18, %3) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (vector<36xf32>, memref<36xf32>, index) -> ()
    %27 = "memref.cast"(%11) : (memref<32xi64>) -> memref<?xi64>
    %28 = "memref.cast"(%12) : (memref<32xi64>) -> memref<?xi64>
    "func.call"(%27, %28, %8) <{callee = @kernel_copy}> : (memref<?xi64>, memref<?xi64>, index) -> ()
    "scf.for"(%3, %8, %6) ({
    ^bb0(%arg3: index):
      %42 = "vector.transfer_read"(%12, %arg3, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<32xi64>, index, i64) -> vector<4xi64>
      "vector.print"(%42) <{punctuation = #vector.punctuation<newline>}> : (vector<4xi64>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %29 = "memref.cast"(%11) : (memref<32xi64>) -> memref<?xi64>
    %30 = "memref.cast"(%13) : (memref<32xi64>) -> memref<?xi64>
    %31 = "memref.cast"(%14) : (memref<32xi64>) -> memref<?xi64>
    "func.call"(%29, %30, %31, %8) <{callee = @kernel_muladd}> : (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> ()
    "scf.for"(%3, %8, %6) ({
    ^bb0(%arg2: index):
      %41 = "vector.transfer_read"(%14, %arg2, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<32xi64>, index, i64) -> vector<4xi64>
      "vector.print"(%41) <{punctuation = #vector.punctuation<newline>}> : (vector<4xi64>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %32 = "memref.cast"(%13) : (memref<32xi64>) -> memref<?xi64>
    %33 = "memref.cast"(%15) : (memref<32xi64>) -> memref<?xi64>
    %34 = "memref.cast"(%14) : (memref<32xi64>) -> memref<?xi64>
    "func.call"(%32, %33, %34, %8) <{callee = @kernel_absdiff}> : (memref<?xi64>, memref<?xi64>, memref<?xi64>, index) -> ()
    "scf.for"(%3, %8, %6) ({
    ^bb0(%arg1: index):
      %40 = "vector.transfer_read"(%14, %arg1, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<32xi64>, index, i64) -> vector<4xi64>
      "vector.print"(%40) <{punctuation = #vector.punctuation<newline>}> : (vector<4xi64>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %35 = "memref.cast"(%16) : (memref<33xf32>) -> memref<?xf32>
    %36 = "memref.cast"(%17) : (memref<33xf32>) -> memref<?xf32>
    %37 = "memref.cast"(%18) : (memref<36xf32>) -> memref<?xf32>
    "func.call"(%35, %36, %37, %9) <{callee = @kernel_addition}> : (memref<?xf32>, memref<?xf32>, memref<?xf32>, index) -> ()
    "scf.for"(%3, %8, %7) ({
    ^bb0(%arg0: index):
      %39 = "vector.transfer_read"(%18, %arg0, %2) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<36xf32>, index, f32) -> vector<8xf32>
      "vector.print"(%39) <{punctuation = #vector.punctuation<newline>}> : (vector<8xf32>) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %38 = "vector.transfer_read"(%18, %8, %2) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<36xf32>, index, f32) -> vector<4xf32>
    "vector.print"(%38) <{punctuation = #vector.punctuation<newline>}> : (vector<4xf32>) -> ()
    "memref.dealloc"(%11) : (memref<32xi64>) -> ()
    "memref.dealloc"(%12) : (memref<32xi64>) -> ()
    "memref.dealloc"(%13) : (memref<32xi64>) -> ()
    "memref.dealloc"(%14) : (memref<32xi64>) -> ()
    "memref.dealloc"(%15) : (memref<32xi64>) -> ()
    "memref.dealloc"(%16) : (memref<33xf32>) -> ()
    "memref.dealloc"(%17) : (memref<33xf32>) -> ()
    "memref.dealloc"(%18) : (memref<36xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_3 {
            input: r#"//-----------------------------------------------------------------------------
// [Pattern: MaskedLoadFolder]
//-----------------------------------------------------------------------------

func.func @fold_maskedload_all_true_dynamic(%base: memref<?xf32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  %ld = vector.maskedload %base[%c0], %mask, %pass_thru
    : memref<?xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

func.func @fold_maskedload_all_true_static(%base: memref<16xf32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  %ld = vector.maskedload %base[%c0], %mask, %pass_thru
    : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

func.func @fold_maskedload_all_false_static(%base: memref<16xf32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [0] : vector<16xi1>
  %ld = vector.maskedload %base[%c0], %mask, %pass_thru
    : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

func.func @fold_maskedload_dynamic_non_zero_idx(%base: memref<?xf32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c8 = arith.constant 8 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  %ld = vector.maskedload %base[%c8], %mask, %pass_thru
    : memref<?xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

//-----------------------------------------------------------------------------
// [Pattern: MaskedStoreFolder]
//-----------------------------------------------------------------------------

func.func @fold_maskedstore_all_true(%base: memref<16xf32>, %value: vector<16xf32>) {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  vector.maskedstore %base[%c0], %mask, %value : memref<16xf32>, vector<16xi1>, vector<16xf32>
  return
}

func.func @fold_maskedstore_all_false(%base: memref<16xf32>, %value: vector<16xf32>)  {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [0] : vector<16xi1>
  vector.maskedstore %base[%c0], %mask, %value : memref<16xf32>, vector<16xi1>, vector<16xf32>
  return
}

//-----------------------------------------------------------------------------
// [Pattern: GatherFolder]
//-----------------------------------------------------------------------------

/// There is no alternative (i.e. simpler) Op for this, hence no-fold.

func.func @no_fold_gather_all_true(%base: memref<16xf32>, %indices: vector<16xi32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  %ld = vector.gather %base[%c0][%indices], %mask, %pass_thru
    : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

func.func @fold_gather_all_true(%base: memref<16xf32>, %indices: vector<16xi32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [0] : vector<16xi1>
  %ld = vector.gather %base[%c0][%indices], %mask, %pass_thru
    : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

//-----------------------------------------------------------------------------
// [Pattern: ScatterFolder]
//-----------------------------------------------------------------------------

/// There is no alternative (i.e. simpler) Op for this, hence no-fold.

func.func @no_fold_scatter_all_true(%base: memref<16xf32>, %indices: vector<16xi32>, %value: vector<16xf32>) {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  vector.scatter %base[%c0][%indices], %mask, %value
    : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
  return
}

func.func @fold_scatter_all_false(%base: memref<16xf32>, %indices: vector<16xi32>, %value: vector<16xf32>) {
  %c0 = arith.constant 0 : index
  %0 = vector.type_cast %base : memref<16xf32> to memref<vector<16xf32>>
  %mask = vector.constant_mask [0] : vector<16xi1>
  vector.scatter %base[%c0][%indices], %mask, %value
    : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
  return
}

//-----------------------------------------------------------------------------
// [Pattern: ExpandLoadFolder]
//-----------------------------------------------------------------------------

func.func @fold_expandload_all_true(%base: memref<16xf32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  %ld = vector.expandload %base[%c0], %mask, %pass_thru
    : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

func.func @fold_expandload_all_false(%base: memref<16xf32>, %pass_thru: vector<16xf32>) -> vector<16xf32> {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [0] : vector<16xi1>
  %ld = vector.expandload %base[%c0], %mask, %pass_thru
    : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
  return %ld : vector<16xf32>
}

//-----------------------------------------------------------------------------
// [Pattern: CompressStoreFolder]
//-----------------------------------------------------------------------------

func.func @fold_compressstore_all_true(%base: memref<16xf32>, %value: vector<16xf32>) {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [16] : vector<16xi1>
  vector.compressstore %base[%c0], %mask, %value  : memref<16xf32>, vector<16xi1>, vector<16xf32>
  return
}

func.func @fold_compressstore_all_false(%base: memref<16xf32>, %value: vector<16xf32>) {
  %c0 = arith.constant 0 : index
  %mask = vector.constant_mask [0] : vector<16xi1>
  vector.compressstore %base[%c0], %mask, %value : memref<16xf32>, vector<16xi1>, vector<16xf32>
  return
}
"#,
            custom: r#"module {
  func.func @fold_maskedload_all_true_dynamic(%arg0: memref<?xf32>, %arg1: vector<16xf32>) -> vector<16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    %1 = vector.maskedload %arg0[%c0], %0, %arg1 : memref<?xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @fold_maskedload_all_true_static(%arg0: memref<16xf32>, %arg1: vector<16xf32>) -> vector<16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    %1 = vector.maskedload %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @fold_maskedload_all_false_static(%arg0: memref<16xf32>, %arg1: vector<16xf32>) -> vector<16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [0] : vector<16xi1>
    %1 = vector.maskedload %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @fold_maskedload_dynamic_non_zero_idx(%arg0: memref<?xf32>, %arg1: vector<16xf32>) -> vector<16xf32> {
    %c8 = arith.constant 8 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    %1 = vector.maskedload %arg0[%c8], %0, %arg1 : memref<?xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @fold_maskedstore_all_true(%arg0: memref<16xf32>, %arg1: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    vector.maskedstore %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32>
    return
  }
  func.func @fold_maskedstore_all_false(%arg0: memref<16xf32>, %arg1: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [0] : vector<16xi1>
    vector.maskedstore %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32>
    return
  }
  func.func @no_fold_gather_all_true(%arg0: memref<16xf32>, %arg1: vector<16xi32>, %arg2: vector<16xf32>) -> vector<16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    %1 = vector.gather %arg0[%c0] [%arg1], %0, %arg2 : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @fold_gather_all_true(%arg0: memref<16xf32>, %arg1: vector<16xi32>, %arg2: vector<16xf32>) -> vector<16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [0] : vector<16xi1>
    %1 = vector.gather %arg0[%c0] [%arg1], %0, %arg2 : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @no_fold_scatter_all_true(%arg0: memref<16xf32>, %arg1: vector<16xi32>, %arg2: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    vector.scatter %arg0[%c0] [%arg1], %0, %arg2 : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
    return
  }
  func.func @fold_scatter_all_false(%arg0: memref<16xf32>, %arg1: vector<16xi32>, %arg2: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    %0 = vector.type_cast %arg0 : memref<16xf32> to memref<vector<16xf32>>
    %1 = vector.constant_mask [0] : vector<16xi1>
    vector.scatter %arg0[%c0] [%arg1], %1, %arg2 : memref<16xf32>, vector<16xi32>, vector<16xi1>, vector<16xf32>
    return
  }
  func.func @fold_expandload_all_true(%arg0: memref<16xf32>, %arg1: vector<16xf32>) -> vector<16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    %1 = vector.expandload %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @fold_expandload_all_false(%arg0: memref<16xf32>, %arg1: vector<16xf32>) -> vector<16xf32> {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [0] : vector<16xi1>
    %1 = vector.expandload %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32> into vector<16xf32>
    return %1 : vector<16xf32>
  }
  func.func @fold_compressstore_all_true(%arg0: memref<16xf32>, %arg1: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [16] : vector<16xi1>
    vector.compressstore %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32>
    return
  }
  func.func @fold_compressstore_all_false(%arg0: memref<16xf32>, %arg1: vector<16xf32>) {
    %c0 = arith.constant 0 : index
    %0 = vector.constant_mask [0] : vector<16xi1>
    vector.compressstore %arg0[%c0], %0, %arg1 : memref<16xf32>, vector<16xi1>, vector<16xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, vector<16xf32>) -> vector<16xf32>, sym_name = "fold_maskedload_all_true_dynamic"}> ({
  ^bb0(%arg30: memref<?xf32>, %arg31: vector<16xf32>):
    %34 = "arith.constant"() <{value = 0 : index}> : () -> index
    %35 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    %36 = "vector.maskedload"(%arg30, %34, %35, %arg31) : (memref<?xf32>, index, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%36) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> vector<16xf32>, sym_name = "fold_maskedload_all_true_static"}> ({
  ^bb0(%arg28: memref<16xf32>, %arg29: vector<16xf32>):
    %31 = "arith.constant"() <{value = 0 : index}> : () -> index
    %32 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    %33 = "vector.maskedload"(%arg28, %31, %32, %arg29) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%33) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> vector<16xf32>, sym_name = "fold_maskedload_all_false_static"}> ({
  ^bb0(%arg26: memref<16xf32>, %arg27: vector<16xf32>):
    %28 = "arith.constant"() <{value = 0 : index}> : () -> index
    %29 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<16xi1>
    %30 = "vector.maskedload"(%arg26, %28, %29, %arg27) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%30) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xf32>, vector<16xf32>) -> vector<16xf32>, sym_name = "fold_maskedload_dynamic_non_zero_idx"}> ({
  ^bb0(%arg24: memref<?xf32>, %arg25: vector<16xf32>):
    %25 = "arith.constant"() <{value = 8 : index}> : () -> index
    %26 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    %27 = "vector.maskedload"(%arg24, %25, %26, %arg25) : (memref<?xf32>, index, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%27) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> (), sym_name = "fold_maskedstore_all_true"}> ({
  ^bb0(%arg22: memref<16xf32>, %arg23: vector<16xf32>):
    %23 = "arith.constant"() <{value = 0 : index}> : () -> index
    %24 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    "vector.maskedstore"(%arg22, %23, %24, %arg23) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> (), sym_name = "fold_maskedstore_all_false"}> ({
  ^bb0(%arg20: memref<16xf32>, %arg21: vector<16xf32>):
    %21 = "arith.constant"() <{value = 0 : index}> : () -> index
    %22 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<16xi1>
    "vector.maskedstore"(%arg20, %21, %22, %arg21) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xi32>, vector<16xf32>) -> vector<16xf32>, sym_name = "no_fold_gather_all_true"}> ({
  ^bb0(%arg17: memref<16xf32>, %arg18: vector<16xi32>, %arg19: vector<16xf32>):
    %18 = "arith.constant"() <{value = 0 : index}> : () -> index
    %19 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    %20 = "vector.gather"(%arg17, %18, %arg18, %19, %arg19) : (memref<16xf32>, index, vector<16xi32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%20) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xi32>, vector<16xf32>) -> vector<16xf32>, sym_name = "fold_gather_all_true"}> ({
  ^bb0(%arg14: memref<16xf32>, %arg15: vector<16xi32>, %arg16: vector<16xf32>):
    %15 = "arith.constant"() <{value = 0 : index}> : () -> index
    %16 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<16xi1>
    %17 = "vector.gather"(%arg14, %15, %arg15, %16, %arg16) : (memref<16xf32>, index, vector<16xi32>, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%17) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xi32>, vector<16xf32>) -> (), sym_name = "no_fold_scatter_all_true"}> ({
  ^bb0(%arg11: memref<16xf32>, %arg12: vector<16xi32>, %arg13: vector<16xf32>):
    %13 = "arith.constant"() <{value = 0 : index}> : () -> index
    %14 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    "vector.scatter"(%arg11, %13, %arg12, %14, %arg13) : (memref<16xf32>, index, vector<16xi32>, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xi32>, vector<16xf32>) -> (), sym_name = "fold_scatter_all_false"}> ({
  ^bb0(%arg8: memref<16xf32>, %arg9: vector<16xi32>, %arg10: vector<16xf32>):
    %10 = "arith.constant"() <{value = 0 : index}> : () -> index
    %11 = "vector.type_cast"(%arg8) : (memref<16xf32>) -> memref<vector<16xf32>>
    %12 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<16xi1>
    "vector.scatter"(%arg8, %10, %arg9, %12, %arg10) : (memref<16xf32>, index, vector<16xi32>, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> vector<16xf32>, sym_name = "fold_expandload_all_true"}> ({
  ^bb0(%arg6: memref<16xf32>, %arg7: vector<16xf32>):
    %7 = "arith.constant"() <{value = 0 : index}> : () -> index
    %8 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    %9 = "vector.expandload"(%arg6, %7, %8, %arg7) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%9) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> vector<16xf32>, sym_name = "fold_expandload_all_false"}> ({
  ^bb0(%arg4: memref<16xf32>, %arg5: vector<16xf32>):
    %4 = "arith.constant"() <{value = 0 : index}> : () -> index
    %5 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<16xi1>
    %6 = "vector.expandload"(%arg4, %4, %5, %arg5) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "func.return"(%6) : (vector<16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> (), sym_name = "fold_compressstore_all_true"}> ({
  ^bb0(%arg2: memref<16xf32>, %arg3: vector<16xf32>):
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 16>}> : () -> vector<16xi1>
    "vector.compressstore"(%arg2, %2, %3, %arg3) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<16xf32>, vector<16xf32>) -> (), sym_name = "fold_compressstore_all_false"}> ({
  ^bb0(%arg0: memref<16xf32>, %arg1: vector<16xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "vector.constant_mask"() <{mask_dim_sizes = array<i64: 0>}> : () -> vector<16xi1>
    "vector.compressstore"(%arg0, %0, %1, %arg1) : (memref<16xf32>, index, vector<16xi1>, vector<16xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_4 {
            input: r#"func.func @add4x2(%0: vector<4x2xf32>) -> vector<4x2xf32> {
  %1 = arith.addf %0, %0: vector<4x2xf32>
  return %1: vector<4x2xf32>
}

// Regression test. Previously, this example would trigger
// CastAwayElementwiseLeadingOneDim as:
//    * `vector<2x[4]x1xf32>`, would be reformulated as
//    * `vector<2x4x1xf32>`.
// With the updated shape, the conversion pattern would incorrectly assume that
// some leading dims have been dropped.
func.func @no_change(%arg0: vector<2x[4]x1xf32>, %arg1: vector<2x[4]x1xf32>) -> vector<2x[4]x1xf32> {
  %1 = arith.mulf %arg0, %arg1 : vector<2x[4]x1xf32>
  return %1 : vector<2x[4]x1xf32>
}

func.func @cast_away_leading_one_dim(%arg0: vector<1x4x1xf32>, %arg1: vector<1x4x1xf32>) -> vector<1x4x1xf32> {
  %1 = arith.mulf %arg0, %arg1 : vector<1x4x1xf32>
  return %1: vector<1x4x1xf32>
}

func.func @cast_away_leading_one_dim_scalable(%arg0: vector<1x[4]x1xf32>, %arg1: vector<1x[4]x1xf32>) -> vector<1x[4]x1xf32> {
  %1 = arith.mulf %arg0, %arg1 : vector<1x[4]x1xf32>
  return %1: vector<1x[4]x1xf32>
}













func.func @add4x4(%0: vector<4x4xf32>, %1: vector<4x4xf32>) -> vector<4x4xf32> {
  %2 = arith.addf %0, %1: vector<4x4xf32>
  %3 = arith.addf %1, %2: vector<4x4xf32>
  return %3: vector<4x4xf32>
}



// Check LHS vector.transfer read is split for each user.






#contraction_accesses1 = [
  affine_map<(i, k, j) -> (i, k)>,
  affine_map<(i, k, j) -> (k, j)>,
  affine_map<(i, k, j) -> (i, j)>
]
#contraction_trait1 = {
  indexing_maps = #contraction_accesses1,
  iterator_types = ["parallel", "reduction", "parallel"]
}

func.func @contraction4x4_ikj_xfer_read(%arg0 : memref<4x2xf32>,
                                   %arg1 : memref<2x4xf32>,
                                   %arg2 : memref<4x4xf32>) {
  %c0 = arith.constant 0 : index
  %cf0 = arith.constant 0.0 : f32

  %0 = vector.transfer_read %arg0[%c0, %c0], %cf0
    { permutation_map = affine_map<(d0, d1) -> (d0, d1)> }
      : memref<4x2xf32>, vector<4x2xf32>

  %1 = vector.transfer_read %arg1[%c0, %c0], %cf0
    { permutation_map = affine_map<(d0, d1) -> (d0, d1)> }
    : memref<2x4xf32>, vector<2x4xf32>

  %2 = vector.transfer_read %arg2[%c0, %c0], %cf0
    { permutation_map = affine_map<(d0, d1) -> (d0, d1)> }
      : memref<4x4xf32>, vector<4x4xf32>

  %3 = vector.contract #contraction_trait1 %0, %1, %2
      : vector<4x2xf32>, vector<2x4xf32> into vector<4x4xf32>

  vector.transfer_write %3, %arg2[%c0, %c0]
    {permutation_map = affine_map<(d0, d1) -> (d0, d1)>}
      : vector<4x4xf32>, memref<4x4xf32>
  return
}

// TODO: Update test with VTR split transform.

func.func @vector_transfers(%arg0: index, %arg1: index) {
  %cst = arith.constant 0.000000e+00 : f32
  %0 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
  %1 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
  %2 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
  %cst_0 = arith.constant 1.000000e+00 : f32
  %cst_1 = arith.constant 2.000000e+00 : f32
  affine.for %arg2 = 0 to %arg0 step 4 {
    affine.for %arg3 = 0 to %arg1 step 4 {
      %4 = vector.transfer_read %0[%arg2, %arg3], %cst {permutation_map = affine_map<(d0, d1) -> (d0, d1)>} : memref<?x?xf32>, vector<4x4xf32>
      %5 = vector.transfer_read %1[%arg2, %arg3], %cst {permutation_map = affine_map<(d0, d1) -> (d0, d1)>} : memref<?x?xf32>, vector<4x4xf32>
      %6 = arith.addf %4, %5 : vector<4x4xf32>
      vector.transfer_write %6, %2[%arg2, %arg3] {permutation_map = affine_map<(d0, d1) -> (d0, d1)>} : vector<4x4xf32>, memref<?x?xf32>
    }
  }
  return
}

func.func @elementwise_unroll(%arg0 : memref<4x4xf32>, %arg1 : memref<4x4xf32>) {
  %c0 = arith.constant 0 : index
  %cf0 = arith.constant 0.0 : f32
  %0 = vector.transfer_read %arg0[%c0, %c0], %cf0 : memref<4x4xf32>, vector<4x4xf32>
  %1 = vector.transfer_read %arg1[%c0, %c0], %cf0 : memref<4x4xf32>, vector<4x4xf32>
  %cond = arith.cmpf ult, %0, %1 : vector<4x4xf32>
  // Vector transfer split pattern only support single user right now.
  %2 = vector.transfer_read %arg0[%c0, %c0], %cf0 : memref<4x4xf32>, vector<4x4xf32>
  %3 = vector.transfer_read %arg1[%c0, %c0], %cf0 : memref<4x4xf32>, vector<4x4xf32>
  %4 = arith.select %cond, %2, %3 : vector<4x4xi1>, vector<4x4xf32>
  vector.transfer_write %4, %arg0[%c0, %c0] : vector<4x4xf32>, memref<4x4xf32>
  return
}

// Check that vector.transfer read/write are split based on contract unrolling.





func.func @contraction4x4_ikj_xfer_read_tensor(%arg0 : tensor<4x2xf32>,
                                          %arg1 : tensor<2x4xf32>,
                                          %arg2 : tensor<4x4xf32>) ->
  tensor<4x4xf32> {
  %c0 = arith.constant 0 : index
  %cf0 = arith.constant 0.0 : f32
  %0 = vector.transfer_read %arg0[%c0, %c0], %cf0 :
    tensor<4x2xf32>, vector<4x2xf32>
  %1 = vector.transfer_read %arg1[%c0, %c0], %cf0 :
    tensor<2x4xf32>, vector<2x4xf32>
  %2 = vector.transfer_read %arg2[%c0, %c0], %cf0 :
    tensor<4x4xf32>, vector<4x4xf32>
  %3 = vector.contract #contraction_trait1 %0, %1, %2
      : vector<4x2xf32>, vector<2x4xf32> into vector<4x4xf32>
  %r = vector.transfer_write %3, %arg2[%c0, %c0]
      : vector<4x4xf32>, tensor<4x4xf32>
  return %r : tensor<4x4xf32>
}

func.func @bubble_down_bitcast_in_extract(%src: vector<4xf32>) -> (f16, f16) {
  %0 = vector.bitcast %src : vector<4xf32> to vector<8xf16>
  %1 = vector.extract %0[3] : f16 from vector<8xf16>
  %2 = vector.extract %0[4] : f16 from vector<8xf16>
  return %1, %2: f16, f16
}

func.func @bubble_down_bitcast_in_strided_slice_extract(%arg0: vector<4xf32>) -> vector<4xf16> {
  %cast = vector.bitcast %arg0: vector<4xf32> to vector<8xf16>
  %0 = vector.extract_strided_slice %cast {offsets = [4], sizes = [4], strides = [1]} : vector<8xf16> to vector<4xf16>
  return %0: vector<4xf16>
}

func.func @bubble_down_bitcast_in_strided_slice_extract_full_last_dim(%arg0: vector<4x2xf32>) -> vector<2x4xf16> {
  %cast = vector.bitcast %arg0: vector<4x2xf32> to vector<4x4xf16>
  %0 = vector.extract_strided_slice %cast {offsets = [1], sizes = [2], strides = [1]} : vector<4x4xf16> to vector<2x4xf16>
  return %0: vector<2x4xf16>
}

func.func @bubble_down_bitcast_in_strided_slice_extract_odd_offset(%arg0: vector<4xf32>) -> vector<4xf16> {
  %cast = vector.bitcast %arg0: vector<4xf32> to vector<8xf16>
  %0 = vector.extract_strided_slice %cast {offsets = [3], sizes = [4], strides = [1]} : vector<8xf16> to vector<4xf16>
  return %0: vector<4xf16>
}

func.func @bubble_down_bitcast_in_strided_slice_extract_odd_size(%arg0: vector<4xf32>) -> vector<3xf16> {
  %cast = vector.bitcast %arg0: vector<4xf32> to vector<8xf16>
  %0 = vector.extract_strided_slice %cast {offsets = [0], sizes = [3], strides = [1]} : vector<8xf16> to vector<3xf16>
  return %0: vector<3xf16>
}

func.func @bubble_up_bitcast_in_insert_i4_i8(%val: vector<32xi4>, %src: vector<8x32xi4>) -> vector<8x16xi8> {
  %0 = vector.insert %val, %src[4] : vector<32xi4> into vector<8x32xi4>
  %1 = vector.bitcast %0 : vector<8x32xi4> to vector<8x16xi8>
  return %1 : vector<8x16xi8>
}

func.func @bubble_up_bitcast_in_insert_i8_i4(%val: vector<16xi8>, %src: vector<8x16xi8>) -> vector<8x32xi4> {
  %0 = vector.insert %val, %src[4] : vector<16xi8> into vector<8x16xi8>
  %1 = vector.bitcast %0 : vector<8x16xi8> to vector<8x32xi4>
  return %1 : vector<8x32xi4>
}

func.func @bubble_up_bitcast_in_insert_i32_f32(%val: vector<16xi32>, %src: vector<8x16xi32>) -> vector<8x16xf32> {
  %0 = vector.insert %val, %src[4] : vector<16xi32> into vector<8x16xi32>
  %1 = vector.bitcast %0 : vector<8x16xi32> to vector<8x16xf32>
  return %1 : vector<8x16xf32>
}

func.func @bubble_up_bitcast_in_insert_scalar(%val: i8, %src: vector<8x16xi8>) -> vector<8x32xi4> {
  %0 = vector.insert %val, %src[4, 8] : i8 into vector<8x16xi8>
  %1 = vector.bitcast %0 : vector<8x16xi8> to vector<8x32xi4>
  return %1 : vector<8x32xi4>
}

func.func @bubble_up_bitcast_in_strided_slice_insert(%dst: vector<8xf16>, %src1: vector<4xf16>, %src2: vector<4xf16>) -> vector<4xf32> {
  %0 = vector.insert_strided_slice %src1, %dst {offsets = [0], strides = [1]} : vector<4xf16> into vector<8xf16>
  %1 = vector.insert_strided_slice %src2, %0   {offsets = [4], strides = [1]} : vector<4xf16> into vector<8xf16>
  %cast = vector.bitcast %1: vector<8xf16> to vector<4xf32>
  return %cast: vector<4xf32>
}

func.func @bubble_up_bitcast_in_strided_slice_insert_odd_offset(%dst: vector<8xf16>, %src: vector<4xf16>) -> vector<4xf32> {
  %0 = vector.insert_strided_slice %src, %dst {offsets = [3], strides = [1]} : vector<4xf16> into vector<8xf16>
  %cast = vector.bitcast %0: vector<8xf16> to vector<4xf32>
  return %cast: vector<4xf32>
}

func.func @bubble_up_bitcast_in_strided_slice_insert_different_rank(%dst: vector<16x4x8xf16>, %src: vector<2x4xf16>) -> vector<16x4x4xf32> {
  %0 = vector.insert_strided_slice %src, %dst {offsets = [0, 0, 2], strides = [1, 1]} : vector<2x4xf16> into vector<16x4x8xf16>
  %cast = vector.bitcast %0: vector<16x4x8xf16> to vector<16x4x4xf32>
  return %cast: vector<16x4x4xf32>
}

func.func @bubble_up_bitcast_in_strided_slice_insert_odd_shape(%dst: vector<2xf16>, %src: vector<1xf16>) -> vector<1xf32> {
  %0 = vector.insert_strided_slice %src, %dst {offsets = [0], strides = [1]} : vector<1xf16> into vector<2xf16>
  %cast = vector.bitcast %0: vector<2xf16> to vector<1xf32>
  return %cast: vector<1xf32>
}

func.func @bubble_up_bitcast_in_strided_slice_insert_larger_odd_shape(%dst: vector<8xf16>, %src: vector<3xf16>) -> vector<4xf32> {
  %0 = vector.insert_strided_slice %src, %dst {offsets = [0], strides = [1]} : vector<3xf16> into vector<8xf16>
  %cast = vector.bitcast %0: vector<8xf16> to vector<4xf32>
  return %cast: vector<4xf32>
}

// Make sure not crash on 0-D vector.
func.func @vec_0D(%arg0: vector<f32>) -> vector<i32> {
  %0 = vector.bitcast %arg0 : vector<f32> to vector<i32>
  return %0 : vector<i32>
}

// Make sure not crash on dynamic index `vector.extract`:
func.func @vector_extract_dynamic_index(%arg0 : vector<4xi32>, %index : index) -> i16 {
  %0 = vector.bitcast %arg0 : vector<4xi32> to vector<8xi16>
  %1 = vector.extract %0[%index] : i16 from vector<8xi16>
  return %1 : i16
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d1)>
#map1 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d2)>
module {
  func.func @add4x2(%arg0: vector<4x2xf32>) -> vector<4x2xf32> {
    %0 = arith.addf %arg0, %arg0 : vector<4x2xf32>
    return %0 : vector<4x2xf32>
  }
  func.func @no_change(%arg0: vector<2x[4]x1xf32>, %arg1: vector<2x[4]x1xf32>) -> vector<2x[4]x1xf32> {
    %0 = arith.mulf %arg0, %arg1 : vector<2x[4]x1xf32>
    return %0 : vector<2x[4]x1xf32>
  }
  func.func @cast_away_leading_one_dim(%arg0: vector<1x4x1xf32>, %arg1: vector<1x4x1xf32>) -> vector<1x4x1xf32> {
    %0 = arith.mulf %arg0, %arg1 : vector<1x4x1xf32>
    return %0 : vector<1x4x1xf32>
  }
  func.func @cast_away_leading_one_dim_scalable(%arg0: vector<1x[4]x1xf32>, %arg1: vector<1x[4]x1xf32>) -> vector<1x[4]x1xf32> {
    %0 = arith.mulf %arg0, %arg1 : vector<1x[4]x1xf32>
    return %0 : vector<1x[4]x1xf32>
  }
  func.func @add4x4(%arg0: vector<4x4xf32>, %arg1: vector<4x4xf32>) -> vector<4x4xf32> {
    %0 = arith.addf %arg0, %arg1 : vector<4x4xf32>
    %1 = arith.addf %arg1, %0 : vector<4x4xf32>
    return %1 : vector<4x4xf32>
  }
  func.func @contraction4x4_ikj_xfer_read(%arg0: memref<4x2xf32>, %arg1: memref<2x4xf32>, %arg2: memref<4x4xf32>) {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = vector.transfer_read %arg0[%c0, %c0], %cst : memref<4x2xf32>, vector<4x2xf32>
    %1 = vector.transfer_read %arg1[%c0, %c0], %cst : memref<2x4xf32>, vector<2x4xf32>
    %2 = vector.transfer_read %arg2[%c0, %c0], %cst : memref<4x4xf32>, vector<4x4xf32>
    %3 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "reduction", "parallel"], kind = #vector.kind<add>} %0, %1, %2 : vector<4x2xf32>, vector<2x4xf32> into vector<4x4xf32>
    vector.transfer_write %3, %arg2[%c0, %c0] : vector<4x4xf32>, memref<4x4xf32>
    return
  }
  func.func @vector_transfers(%arg0: index, %arg1: index) {
    %cst = arith.constant 0.000000e+00 : f32
    %alloc = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
    %alloc_0 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
    %alloc_1 = memref.alloc(%arg0, %arg1) : memref<?x?xf32>
    %cst_2 = arith.constant 1.000000e+00 : f32
    %cst_3 = arith.constant 2.000000e+00 : f32
    affine.for %arg2 = 0 to %arg0 step 4 {
      affine.for %arg3 = 0 to %arg1 step 4 {
        %0 = vector.transfer_read %alloc[%arg2, %arg3], %cst : memref<?x?xf32>, vector<4x4xf32>
        %1 = vector.transfer_read %alloc_0[%arg2, %arg3], %cst : memref<?x?xf32>, vector<4x4xf32>
        %2 = arith.addf %0, %1 : vector<4x4xf32>
        vector.transfer_write %2, %alloc_1[%arg2, %arg3] : vector<4x4xf32>, memref<?x?xf32>
      }
    }
    return
  }
  func.func @elementwise_unroll(%arg0: memref<4x4xf32>, %arg1: memref<4x4xf32>) {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = vector.transfer_read %arg0[%c0, %c0], %cst : memref<4x4xf32>, vector<4x4xf32>
    %1 = vector.transfer_read %arg1[%c0, %c0], %cst : memref<4x4xf32>, vector<4x4xf32>
    %2 = arith.cmpf ult, %0, %1 : vector<4x4xf32>
    %3 = vector.transfer_read %arg0[%c0, %c0], %cst : memref<4x4xf32>, vector<4x4xf32>
    %4 = vector.transfer_read %arg1[%c0, %c0], %cst : memref<4x4xf32>, vector<4x4xf32>
    %5 = arith.select %2, %3, %4 : vector<4x4xi1>, vector<4x4xf32>
    vector.transfer_write %5, %arg0[%c0, %c0] : vector<4x4xf32>, memref<4x4xf32>
    return
  }
  func.func @contraction4x4_ikj_xfer_read_tensor(%arg0: tensor<4x2xf32>, %arg1: tensor<2x4xf32>, %arg2: tensor<4x4xf32>) -> tensor<4x4xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %0 = vector.transfer_read %arg0[%c0, %c0], %cst : tensor<4x2xf32>, vector<4x2xf32>
    %1 = vector.transfer_read %arg1[%c0, %c0], %cst : tensor<2x4xf32>, vector<2x4xf32>
    %2 = vector.transfer_read %arg2[%c0, %c0], %cst : tensor<4x4xf32>, vector<4x4xf32>
    %3 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "reduction", "parallel"], kind = #vector.kind<add>} %0, %1, %2 : vector<4x2xf32>, vector<2x4xf32> into vector<4x4xf32>
    %4 = vector.transfer_write %3, %arg2[%c0, %c0] : vector<4x4xf32>, tensor<4x4xf32>
    return %4 : tensor<4x4xf32>
  }
  func.func @bubble_down_bitcast_in_extract(%arg0: vector<4xf32>) -> (f16, f16) {
    %0 = vector.bitcast %arg0 : vector<4xf32> to vector<8xf16>
    %1 = vector.extract %0[3] : f16 from vector<8xf16>
    %2 = vector.extract %0[4] : f16 from vector<8xf16>
    return %1, %2 : f16, f16
  }
  func.func @bubble_down_bitcast_in_strided_slice_extract(%arg0: vector<4xf32>) -> vector<4xf16> {
    %0 = vector.bitcast %arg0 : vector<4xf32> to vector<8xf16>
    %1 = vector.extract_strided_slice %0 {offsets = [4], sizes = [4], strides = [1]} : vector<8xf16> to vector<4xf16>
    return %1 : vector<4xf16>
  }
  func.func @bubble_down_bitcast_in_strided_slice_extract_full_last_dim(%arg0: vector<4x2xf32>) -> vector<2x4xf16> {
    %0 = vector.bitcast %arg0 : vector<4x2xf32> to vector<4x4xf16>
    %1 = vector.extract_strided_slice %0 {offsets = [1], sizes = [2], strides = [1]} : vector<4x4xf16> to vector<2x4xf16>
    return %1 : vector<2x4xf16>
  }
  func.func @bubble_down_bitcast_in_strided_slice_extract_odd_offset(%arg0: vector<4xf32>) -> vector<4xf16> {
    %0 = vector.bitcast %arg0 : vector<4xf32> to vector<8xf16>
    %1 = vector.extract_strided_slice %0 {offsets = [3], sizes = [4], strides = [1]} : vector<8xf16> to vector<4xf16>
    return %1 : vector<4xf16>
  }
  func.func @bubble_down_bitcast_in_strided_slice_extract_odd_size(%arg0: vector<4xf32>) -> vector<3xf16> {
    %0 = vector.bitcast %arg0 : vector<4xf32> to vector<8xf16>
    %1 = vector.extract_strided_slice %0 {offsets = [0], sizes = [3], strides = [1]} : vector<8xf16> to vector<3xf16>
    return %1 : vector<3xf16>
  }
  func.func @bubble_up_bitcast_in_insert_i4_i8(%arg0: vector<32xi4>, %arg1: vector<8x32xi4>) -> vector<8x16xi8> {
    %0 = vector.insert %arg0, %arg1 [4] : vector<32xi4> into vector<8x32xi4>
    %1 = vector.bitcast %0 : vector<8x32xi4> to vector<8x16xi8>
    return %1 : vector<8x16xi8>
  }
  func.func @bubble_up_bitcast_in_insert_i8_i4(%arg0: vector<16xi8>, %arg1: vector<8x16xi8>) -> vector<8x32xi4> {
    %0 = vector.insert %arg0, %arg1 [4] : vector<16xi8> into vector<8x16xi8>
    %1 = vector.bitcast %0 : vector<8x16xi8> to vector<8x32xi4>
    return %1 : vector<8x32xi4>
  }
  func.func @bubble_up_bitcast_in_insert_i32_f32(%arg0: vector<16xi32>, %arg1: vector<8x16xi32>) -> vector<8x16xf32> {
    %0 = vector.insert %arg0, %arg1 [4] : vector<16xi32> into vector<8x16xi32>
    %1 = vector.bitcast %0 : vector<8x16xi32> to vector<8x16xf32>
    return %1 : vector<8x16xf32>
  }
  func.func @bubble_up_bitcast_in_insert_scalar(%arg0: i8, %arg1: vector<8x16xi8>) -> vector<8x32xi4> {
    %0 = vector.insert %arg0, %arg1 [4, 8] : i8 into vector<8x16xi8>
    %1 = vector.bitcast %0 : vector<8x16xi8> to vector<8x32xi4>
    return %1 : vector<8x32xi4>
  }
  func.func @bubble_up_bitcast_in_strided_slice_insert(%arg0: vector<8xf16>, %arg1: vector<4xf16>, %arg2: vector<4xf16>) -> vector<4xf32> {
    %0 = vector.insert_strided_slice %arg1, %arg0 {offsets = [0], strides = [1]} : vector<4xf16> into vector<8xf16>
    %1 = vector.insert_strided_slice %arg2, %0 {offsets = [4], strides = [1]} : vector<4xf16> into vector<8xf16>
    %2 = vector.bitcast %1 : vector<8xf16> to vector<4xf32>
    return %2 : vector<4xf32>
  }
  func.func @bubble_up_bitcast_in_strided_slice_insert_odd_offset(%arg0: vector<8xf16>, %arg1: vector<4xf16>) -> vector<4xf32> {
    %0 = vector.insert_strided_slice %arg1, %arg0 {offsets = [3], strides = [1]} : vector<4xf16> into vector<8xf16>
    %1 = vector.bitcast %0 : vector<8xf16> to vector<4xf32>
    return %1 : vector<4xf32>
  }
  func.func @bubble_up_bitcast_in_strided_slice_insert_different_rank(%arg0: vector<16x4x8xf16>, %arg1: vector<2x4xf16>) -> vector<16x4x4xf32> {
    %0 = vector.insert_strided_slice %arg1, %arg0 {offsets = [0, 0, 2], strides = [1, 1]} : vector<2x4xf16> into vector<16x4x8xf16>
    %1 = vector.bitcast %0 : vector<16x4x8xf16> to vector<16x4x4xf32>
    return %1 : vector<16x4x4xf32>
  }
  func.func @bubble_up_bitcast_in_strided_slice_insert_odd_shape(%arg0: vector<2xf16>, %arg1: vector<1xf16>) -> vector<1xf32> {
    %0 = vector.insert_strided_slice %arg1, %arg0 {offsets = [0], strides = [1]} : vector<1xf16> into vector<2xf16>
    %1 = vector.bitcast %0 : vector<2xf16> to vector<1xf32>
    return %1 : vector<1xf32>
  }
  func.func @bubble_up_bitcast_in_strided_slice_insert_larger_odd_shape(%arg0: vector<8xf16>, %arg1: vector<3xf16>) -> vector<4xf32> {
    %0 = vector.insert_strided_slice %arg1, %arg0 {offsets = [0], strides = [1]} : vector<3xf16> into vector<8xf16>
    %1 = vector.bitcast %0 : vector<8xf16> to vector<4xf32>
    return %1 : vector<4xf32>
  }
  func.func @vec_0D(%arg0: vector<f32>) -> vector<i32> {
    %0 = vector.bitcast %arg0 : vector<f32> to vector<i32>
    return %0 : vector<i32>
  }
  func.func @vector_extract_dynamic_index(%arg0: vector<4xi32>, %arg1: index) -> i16 {
    %0 = vector.bitcast %arg0 : vector<4xi32> to vector<8xi16>
    %1 = vector.extract %0[%arg1] : i16 from vector<8xi16>
    return %1 : i16
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map3 = affine_map<(d0, d1, d2) -> (d0, d2)>
#map4 = affine_map<() -> (0)>
#map5 = affine_map<()[s0] -> (s0)>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x2xf32>) -> vector<4x2xf32>, sym_name = "add4x2"}> ({
  ^bb0(%arg47: vector<4x2xf32>):
    %68 = "arith.addf"(%arg47, %arg47) <{fastmath = #arith.fastmath<none>}> : (vector<4x2xf32>, vector<4x2xf32>) -> vector<4x2xf32>
    "func.return"(%68) : (vector<4x2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2x[4]x1xf32>, vector<2x[4]x1xf32>) -> vector<2x[4]x1xf32>, sym_name = "no_change"}> ({
  ^bb0(%arg45: vector<2x[4]x1xf32>, %arg46: vector<2x[4]x1xf32>):
    %67 = "arith.mulf"(%arg45, %arg46) <{fastmath = #arith.fastmath<none>}> : (vector<2x[4]x1xf32>, vector<2x[4]x1xf32>) -> vector<2x[4]x1xf32>
    "func.return"(%67) : (vector<2x[4]x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x4x1xf32>, vector<1x4x1xf32>) -> vector<1x4x1xf32>, sym_name = "cast_away_leading_one_dim"}> ({
  ^bb0(%arg43: vector<1x4x1xf32>, %arg44: vector<1x4x1xf32>):
    %66 = "arith.mulf"(%arg43, %arg44) <{fastmath = #arith.fastmath<none>}> : (vector<1x4x1xf32>, vector<1x4x1xf32>) -> vector<1x4x1xf32>
    "func.return"(%66) : (vector<1x4x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x[4]x1xf32>, vector<1x[4]x1xf32>) -> vector<1x[4]x1xf32>, sym_name = "cast_away_leading_one_dim_scalable"}> ({
  ^bb0(%arg41: vector<1x[4]x1xf32>, %arg42: vector<1x[4]x1xf32>):
    %65 = "arith.mulf"(%arg41, %arg42) <{fastmath = #arith.fastmath<none>}> : (vector<1x[4]x1xf32>, vector<1x[4]x1xf32>) -> vector<1x[4]x1xf32>
    "func.return"(%65) : (vector<1x[4]x1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x4xf32>, vector<4x4xf32>) -> vector<4x4xf32>, sym_name = "add4x4"}> ({
  ^bb0(%arg39: vector<4x4xf32>, %arg40: vector<4x4xf32>):
    %63 = "arith.addf"(%arg39, %arg40) <{fastmath = #arith.fastmath<none>}> : (vector<4x4xf32>, vector<4x4xf32>) -> vector<4x4xf32>
    %64 = "arith.addf"(%arg40, %63) <{fastmath = #arith.fastmath<none>}> : (vector<4x4xf32>, vector<4x4xf32>) -> vector<4x4xf32>
    "func.return"(%64) : (vector<4x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x2xf32>, memref<2x4xf32>, memref<4x4xf32>) -> (), sym_name = "contraction4x4_ikj_xfer_read"}> ({
  ^bb0(%arg36: memref<4x2xf32>, %arg37: memref<2x4xf32>, %arg38: memref<4x4xf32>):
    %57 = "arith.constant"() <{value = 0 : index}> : () -> index
    %58 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %59 = "vector.transfer_read"(%arg36, %57, %57, %58) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x2xf32>, index, index, f32) -> vector<4x2xf32>
    %60 = "vector.transfer_read"(%arg37, %57, %57, %58) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<2x4xf32>, index, index, f32) -> vector<2x4xf32>
    %61 = "vector.transfer_read"(%arg38, %57, %57, %58) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x4xf32>, index, index, f32) -> vector<4x4xf32>
    %62 = "vector.contract"(%59, %60, %61) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map1, #map2, #map3], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<reduction>, #vector.iterator_type<parallel>], kind = #vector.kind<add>}> : (vector<4x2xf32>, vector<2x4xf32>, vector<4x4xf32>) -> vector<4x4xf32>
    "vector.transfer_write"(%62, %arg38, %57, %57) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xf32>, memref<4x4xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "vector_transfers"}> ({
  ^bb0(%arg32: index, %arg33: index):
    %48 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %49 = "memref.alloc"(%arg32, %arg33) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %50 = "memref.alloc"(%arg32, %arg33) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %51 = "memref.alloc"(%arg32, %arg33) <{operandSegmentSizes = array<i32: 2, 0>}> : (index, index) -> memref<?x?xf32>
    %52 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %53 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    "affine.for"(%arg32) <{lowerBoundMap = #map4, operandSegmentSizes = array<i32: 0, 1, 0>, step = 4 : index, upperBoundMap = #map5}> ({
    ^bb0(%arg34: index):
      "affine.for"(%arg33) <{lowerBoundMap = #map4, operandSegmentSizes = array<i32: 0, 1, 0>, step = 4 : index, upperBoundMap = #map5}> ({
      ^bb0(%arg35: index):
        %54 = "vector.transfer_read"(%49, %arg34, %arg35, %48) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<?x?xf32>, index, index, f32) -> vector<4x4xf32>
        %55 = "vector.transfer_read"(%50, %arg34, %arg35, %48) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<?x?xf32>, index, index, f32) -> vector<4x4xf32>
        %56 = "arith.addf"(%54, %55) <{fastmath = #arith.fastmath<none>}> : (vector<4x4xf32>, vector<4x4xf32>) -> vector<4x4xf32>
        "vector.transfer_write"(%56, %51, %arg34, %arg35) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xf32>, memref<?x?xf32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : (index) -> ()
      "affine.yield"() : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x4xf32>, memref<4x4xf32>) -> (), sym_name = "elementwise_unroll"}> ({
  ^bb0(%arg30: memref<4x4xf32>, %arg31: memref<4x4xf32>):
    %40 = "arith.constant"() <{value = 0 : index}> : () -> index
    %41 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %42 = "vector.transfer_read"(%arg30, %40, %40, %41) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x4xf32>, index, index, f32) -> vector<4x4xf32>
    %43 = "vector.transfer_read"(%arg31, %40, %40, %41) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x4xf32>, index, index, f32) -> vector<4x4xf32>
    %44 = "arith.cmpf"(%42, %43) <{fastmath = #arith.fastmath<none>, predicate = 11 : i64}> : (vector<4x4xf32>, vector<4x4xf32>) -> vector<4x4xi1>
    %45 = "vector.transfer_read"(%arg30, %40, %40, %41) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x4xf32>, index, index, f32) -> vector<4x4xf32>
    %46 = "vector.transfer_read"(%arg31, %40, %40, %41) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x4xf32>, index, index, f32) -> vector<4x4xf32>
    %47 = "arith.select"(%44, %45, %46) : (vector<4x4xi1>, vector<4x4xf32>, vector<4x4xf32>) -> vector<4x4xf32>
    "vector.transfer_write"(%47, %arg30, %40, %40) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xf32>, memref<4x4xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4x2xf32>, tensor<2x4xf32>, tensor<4x4xf32>) -> tensor<4x4xf32>, sym_name = "contraction4x4_ikj_xfer_read_tensor"}> ({
  ^bb0(%arg27: tensor<4x2xf32>, %arg28: tensor<2x4xf32>, %arg29: tensor<4x4xf32>):
    %33 = "arith.constant"() <{value = 0 : index}> : () -> index
    %34 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %35 = "vector.transfer_read"(%arg27, %33, %33, %34) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (tensor<4x2xf32>, index, index, f32) -> vector<4x2xf32>
    %36 = "vector.transfer_read"(%arg28, %33, %33, %34) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (tensor<2x4xf32>, index, index, f32) -> vector<2x4xf32>
    %37 = "vector.transfer_read"(%arg29, %33, %33, %34) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (tensor<4x4xf32>, index, index, f32) -> vector<4x4xf32>
    %38 = "vector.contract"(%35, %36, %37) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map1, #map2, #map3], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<reduction>, #vector.iterator_type<parallel>], kind = #vector.kind<add>}> : (vector<4x2xf32>, vector<2x4xf32>, vector<4x4xf32>) -> vector<4x4xf32>
    %39 = "vector.transfer_write"(%38, %arg29, %33, %33) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xf32>, tensor<4x4xf32>, index, index) -> tensor<4x4xf32>
    "func.return"(%39) : (tensor<4x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> (f16, f16), sym_name = "bubble_down_bitcast_in_extract"}> ({
  ^bb0(%arg26: vector<4xf32>):
    %30 = "vector.bitcast"(%arg26) : (vector<4xf32>) -> vector<8xf16>
    %31 = "vector.extract"(%30) <{static_position = array<i64: 3>}> : (vector<8xf16>) -> f16
    %32 = "vector.extract"(%30) <{static_position = array<i64: 4>}> : (vector<8xf16>) -> f16
    "func.return"(%31, %32) : (f16, f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf16>, sym_name = "bubble_down_bitcast_in_strided_slice_extract"}> ({
  ^bb0(%arg25: vector<4xf32>):
    %28 = "vector.bitcast"(%arg25) : (vector<4xf32>) -> vector<8xf16>
    %29 = "vector.extract_strided_slice"(%28) <{offsets = [4], sizes = [4], strides = [1]}> : (vector<8xf16>) -> vector<4xf16>
    "func.return"(%29) : (vector<4xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x2xf32>) -> vector<2x4xf16>, sym_name = "bubble_down_bitcast_in_strided_slice_extract_full_last_dim"}> ({
  ^bb0(%arg24: vector<4x2xf32>):
    %26 = "vector.bitcast"(%arg24) : (vector<4x2xf32>) -> vector<4x4xf16>
    %27 = "vector.extract_strided_slice"(%26) <{offsets = [1], sizes = [2], strides = [1]}> : (vector<4x4xf16>) -> vector<2x4xf16>
    "func.return"(%27) : (vector<2x4xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> vector<4xf16>, sym_name = "bubble_down_bitcast_in_strided_slice_extract_odd_offset"}> ({
  ^bb0(%arg23: vector<4xf32>):
    %24 = "vector.bitcast"(%arg23) : (vector<4xf32>) -> vector<8xf16>
    %25 = "vector.extract_strided_slice"(%24) <{offsets = [3], sizes = [4], strides = [1]}> : (vector<8xf16>) -> vector<4xf16>
    "func.return"(%25) : (vector<4xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf32>) -> vector<3xf16>, sym_name = "bubble_down_bitcast_in_strided_slice_extract_odd_size"}> ({
  ^bb0(%arg22: vector<4xf32>):
    %22 = "vector.bitcast"(%arg22) : (vector<4xf32>) -> vector<8xf16>
    %23 = "vector.extract_strided_slice"(%22) <{offsets = [0], sizes = [3], strides = [1]}> : (vector<8xf16>) -> vector<3xf16>
    "func.return"(%23) : (vector<3xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<32xi4>, vector<8x32xi4>) -> vector<8x16xi8>, sym_name = "bubble_up_bitcast_in_insert_i4_i8"}> ({
  ^bb0(%arg20: vector<32xi4>, %arg21: vector<8x32xi4>):
    %20 = "vector.insert"(%arg20, %arg21) <{static_position = array<i64: 4>}> : (vector<32xi4>, vector<8x32xi4>) -> vector<8x32xi4>
    %21 = "vector.bitcast"(%20) : (vector<8x32xi4>) -> vector<8x16xi8>
    "func.return"(%21) : (vector<8x16xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xi8>, vector<8x16xi8>) -> vector<8x32xi4>, sym_name = "bubble_up_bitcast_in_insert_i8_i4"}> ({
  ^bb0(%arg18: vector<16xi8>, %arg19: vector<8x16xi8>):
    %18 = "vector.insert"(%arg18, %arg19) <{static_position = array<i64: 4>}> : (vector<16xi8>, vector<8x16xi8>) -> vector<8x16xi8>
    %19 = "vector.bitcast"(%18) : (vector<8x16xi8>) -> vector<8x32xi4>
    "func.return"(%19) : (vector<8x32xi4>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xi32>, vector<8x16xi32>) -> vector<8x16xf32>, sym_name = "bubble_up_bitcast_in_insert_i32_f32"}> ({
  ^bb0(%arg16: vector<16xi32>, %arg17: vector<8x16xi32>):
    %16 = "vector.insert"(%arg16, %arg17) <{static_position = array<i64: 4>}> : (vector<16xi32>, vector<8x16xi32>) -> vector<8x16xi32>
    %17 = "vector.bitcast"(%16) : (vector<8x16xi32>) -> vector<8x16xf32>
    "func.return"(%17) : (vector<8x16xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i8, vector<8x16xi8>) -> vector<8x32xi4>, sym_name = "bubble_up_bitcast_in_insert_scalar"}> ({
  ^bb0(%arg14: i8, %arg15: vector<8x16xi8>):
    %14 = "vector.insert"(%arg14, %arg15) <{static_position = array<i64: 4, 8>}> : (i8, vector<8x16xi8>) -> vector<8x16xi8>
    %15 = "vector.bitcast"(%14) : (vector<8x16xi8>) -> vector<8x32xi4>
    "func.return"(%15) : (vector<8x32xi4>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf16>, vector<4xf16>, vector<4xf16>) -> vector<4xf32>, sym_name = "bubble_up_bitcast_in_strided_slice_insert"}> ({
  ^bb0(%arg11: vector<8xf16>, %arg12: vector<4xf16>, %arg13: vector<4xf16>):
    %11 = "vector.insert_strided_slice"(%arg12, %arg11) <{offsets = [0], strides = [1]}> : (vector<4xf16>, vector<8xf16>) -> vector<8xf16>
    %12 = "vector.insert_strided_slice"(%arg13, %11) <{offsets = [4], strides = [1]}> : (vector<4xf16>, vector<8xf16>) -> vector<8xf16>
    %13 = "vector.bitcast"(%12) : (vector<8xf16>) -> vector<4xf32>
    "func.return"(%13) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf16>, vector<4xf16>) -> vector<4xf32>, sym_name = "bubble_up_bitcast_in_strided_slice_insert_odd_offset"}> ({
  ^bb0(%arg9: vector<8xf16>, %arg10: vector<4xf16>):
    %9 = "vector.insert_strided_slice"(%arg10, %arg9) <{offsets = [3], strides = [1]}> : (vector<4xf16>, vector<8xf16>) -> vector<8xf16>
    %10 = "vector.bitcast"(%9) : (vector<8xf16>) -> vector<4xf32>
    "func.return"(%10) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16x4x8xf16>, vector<2x4xf16>) -> vector<16x4x4xf32>, sym_name = "bubble_up_bitcast_in_strided_slice_insert_different_rank"}> ({
  ^bb0(%arg7: vector<16x4x8xf16>, %arg8: vector<2x4xf16>):
    %7 = "vector.insert_strided_slice"(%arg8, %arg7) <{offsets = [0, 0, 2], strides = [1, 1]}> : (vector<2x4xf16>, vector<16x4x8xf16>) -> vector<16x4x8xf16>
    %8 = "vector.bitcast"(%7) : (vector<16x4x8xf16>) -> vector<16x4x4xf32>
    "func.return"(%8) : (vector<16x4x4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<1xf16>) -> vector<1xf32>, sym_name = "bubble_up_bitcast_in_strided_slice_insert_odd_shape"}> ({
  ^bb0(%arg5: vector<2xf16>, %arg6: vector<1xf16>):
    %5 = "vector.insert_strided_slice"(%arg6, %arg5) <{offsets = [0], strides = [1]}> : (vector<1xf16>, vector<2xf16>) -> vector<2xf16>
    %6 = "vector.bitcast"(%5) : (vector<2xf16>) -> vector<1xf32>
    "func.return"(%6) : (vector<1xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf16>, vector<3xf16>) -> vector<4xf32>, sym_name = "bubble_up_bitcast_in_strided_slice_insert_larger_odd_shape"}> ({
  ^bb0(%arg3: vector<8xf16>, %arg4: vector<3xf16>):
    %3 = "vector.insert_strided_slice"(%arg4, %arg3) <{offsets = [0], strides = [1]}> : (vector<3xf16>, vector<8xf16>) -> vector<8xf16>
    %4 = "vector.bitcast"(%3) : (vector<8xf16>) -> vector<4xf32>
    "func.return"(%4) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<f32>) -> vector<i32>, sym_name = "vec_0D"}> ({
  ^bb0(%arg2: vector<f32>):
    %2 = "vector.bitcast"(%arg2) : (vector<f32>) -> vector<i32>
    "func.return"(%2) : (vector<i32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>, index) -> i16, sym_name = "vector_extract_dynamic_index"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: index):
    %0 = "vector.bitcast"(%arg0) : (vector<4xi32>) -> vector<8xi16>
    %1 = "vector.extract"(%0, %arg1) <{static_position = array<i64: -9223372036854775808>}> : (vector<8xi16>, index) -> i16
    "func.return"(%1) : (i16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_5 {
            input: r#"// DEFINE: %{compile} = mlir-opt %s \
// DEFINE:   --convert-vector-to-scf --convert-scf-to-cf  --convert-vector-to-llvm='enable-arm-sve enable-arm-bf16' \
// DEFINE:   --expand-strided-metadata --convert-to-llvm --finalize-memref-to-llvm  \
// DEFINE:   --lower-affine --convert-arith-to-llvm --reconcile-unrealized-casts \
// DEFINE: -o %t

// DEFINE: %{entry_point} = main

// DEFINE: %{run} = %mcr_aarch64_cmd %t -e %{entry_point} -entry-point-result=void  --march=aarch64 --mattr="+sve,+bf16" \
// DEFINE:    -shared-libs=%mlir_runner_utils,%mlir_c_runner_utils,%native_mlir_arm_runner_utils


#packed_maps = [
  affine_map<(m, n, k) -> (m, k)>,
  affine_map<(m, n, k) -> (n, k)>,
  affine_map<(m, n, k) -> (m, n)>
]

//
// Test the lowering of `vector.contract` using the `LowerContractionToSVEBFMMLAPattern`
//
// The operation that the `vector.contract` in this test performs is matrix
// multiplication with accumulate
//     OUT = ACC + LHS * RHS
// of two BFloat16 matrices LHS and RHS, and a Float32 matrix ACC into a Float32 OUT.
//
// Tested are calculations as well as that the relevant `ArmSVE` dialect
// operation ('arm_sve.intr.bfmmla`) is emitted.
//
// That pattern above handles (therefore this test prepares) input/output vectors with
// specific shapes:
//   * LHS:      vector<Mx4xbf16>
//   * RHS:      vector<[N]x4xbf16>
//   * ACC, OUT: vector<Mx[N]xf32>
// Note that the RHS is transposed.
// This data layout makes it efficient to load data into SVE
// registers in the layout expected by te BFMMLA instruction.
// Such a `vector.contract` is representative of the code we aim to generate
// by scalable vectorisation of `linalg.mmt4d`.
// See mlir/lib/Dialect/ArmSVE/Transforms/LowerContractToSVEPatterns.cpp
// for more information and rationale about these shapes.
//
// In this specific test we use M == 4 and N == 4
//

// Allocate and initialise a memref containing test data for use as the ACC
// operand. The memref has one dynamic dimension whose extent depends on the
// runtime value of VSCALE.
//
// The input parameter `%in` is a vector that is replicated VSCALE times
// across the columns of the memref.
func.func private @prepareAccTestData(%in: vector<4x4xf32>) -> memref<4x?xf32> {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index

  %vs = vector.vscale
  %nCols = arith.muli %c4, %vs : index
  %mem = memref.alloc(%nCols) : memref<4x?xf32>

  scf.for %j = %c0 to %nCols step %c4 {
    vector.transfer_write %in, %mem[%c0, %j] {in_bounds = [true, true]} : vector<4x4xf32>, memref<4x?xf32>
  }

  return %mem : memref<4x?xf32>
}

// Allocate and initialise a memref containing test data for use as the LHS
// operand. This function just writes the parameter `%in` into the memref.
// The size of the LHS does not depends on VSCALE.
func.func private @prepareLHSTestData(%in: vector<4x4xbf16>) -> memref<4x4xbf16> {
  %c0 = arith.constant 0 : index

  %mem = memref.alloc() : memref<4x4xbf16>
  vector.transfer_write %in, %mem[%c0, %c0] {in_bounds = [true, true]} : vector<4x4xbf16>, memref<4x4xbf16>

  return %mem : memref<4x4xbf16>
}

// Allocate and initialise a memref containing test data for use as the RHS
// operand. The memref has one dynamic dimension whose extent depends on the
// runtime value of VSCALE.
//
// The input parameter `%in` is a vector that is replicated VSCALE times
// across the rows of the memref.
//
// For convenience, flatten the memref, since the RHS vector is read first as a
// single-dimensional scalable vector and then cast into [N]x4 shape.
func.func private @prepareRHSTestData(%in: vector<4x4xbf16>) -> memref<?xbf16> {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index

  %vs = vector.vscale
  %nRows = arith.muli %c4, %vs : index
  %mem = memref.alloc(%nRows) : memref<?x4xbf16>

  scf.for %i = %c0 to %nRows step %c4 {
    vector.transfer_write %in, %mem[%i, %c0] {in_bounds = [true, true]} : vector<4x4xbf16>, memref<?x4xbf16>
  }

  %mem_out = memref.collapse_shape %mem [[0, 1]] : memref<?x4xbf16> into memref<?xbf16>
  return %mem_out : memref<?xbf16>
}


func.func @test_bfmmla() {

  %c0 = arith.constant 0 : index
  %c0_f32 = arith.constant 0.0 : f32
  %c0_bf16 = arith.constant 0.0 : bf16

  // Accumulator test data
  %acc_cst = arith.constant dense<[[ 0.7,  1.0, -0.1,  1.8],
                                   [-0.5,  0.9,  0.7, -0.7],
                                   [ 0.5, -1.3, -2.2,  0.1],
                                   [-0.7,  1.0,  1.7, -1.0]]> : vector<4x4xf32>

  %acc_mem = func.call @prepareAccTestData(%acc_cst) : (vector<4x4xf32>) -> memref<4x?xf32>
  %acc = vector.transfer_read %acc_mem[%c0, %c0], %c0_f32 {in_bounds = [true, true]} : memref<4x?xf32>, vector<4x[4]xf32>

  // LHS test data
  %lhs_cst = arith.constant dense<[[ 0.1,  0.7, -0.9,  1.3],
                                   [-1.6,  0.7, -0.3, -0.3],
                                   [-0.4,  0.6,  0.8, -0.5],
                                   [-0.6, -1.0, -1.0, -1.0]]> : vector<4x4xbf16>

  %lhs_mem = func.call @prepareLHSTestData(%lhs_cst) : (vector<4x4xbf16>) -> memref<4x4xbf16>
  %lhs = vector.transfer_read %lhs_mem[%c0, %c0], %c0_bf16 {in_bounds = [true, true]} : memref<4x4xbf16>, vector<4x4xbf16>

  // RHS test data
  %rhs_cst = arith.constant dense<[[ 0.6,  1.3,  0.1, -0.9],
                                   [ 0.5,  1.6,  1.8,  1.6],
                                   [-0.2,  0.4,  1.0,  0.4],
                                   [-1.3, -0.2, -2.2,  0.3]]> : vector<4x4xbf16>

  %rhs_mem = func.call @prepareRHSTestData(%rhs_cst) : (vector<4x4xbf16>) -> memref<?xbf16>
  %rhs_flat = vector.transfer_read %rhs_mem[%c0], %c0_bf16 {in_bounds = [true]} :  memref<?xbf16>, vector<[16]xbf16>
  %rhs = vector.shape_cast %rhs_flat : vector<[16]xbf16> to vector<[4]x4xbf16>

  // Matrix multiplication and accumulate with transposed RHS.
  %0 = vector.contract {indexing_maps = #packed_maps,
                        iterator_types = ["parallel", "parallel", "reduction"],
                        kind = #vector.kind<add>} %lhs, %rhs, %acc
    : vector<4x4xbf16>, vector<[4]x4xbf16> into vector<4x[4]xf32>

  // Display the result of the multiplication
  vector.print str "Result(BFMMLA):\n"
  %u0 = vector.extract %0[0] : vector<[4]xf32> from vector<4x[4]xf32>
  %u1 = vector.extract %0[1] : vector<[4]xf32> from vector<4x[4]xf32>
  %u2 = vector.extract %0[2] : vector<[4]xf32> from vector<4x[4]xf32>
  %u3 = vector.extract %0[3] : vector<[4]xf32> from vector<4x[4]xf32>
  vector.print %u0 : vector<[4]xf32>
  vector.print %u1 : vector<[4]xf32>
  vector.print %u2 : vector<[4]xf32>
  vector.print %u3 : vector<[4]xf32>

  // Deallocate the buffers.
  memref.dealloc %acc_mem : memref<4x?xf32>
  memref.dealloc %lhs_mem : memref<4x4xbf16>
  memref.dealloc %rhs_mem : memref<?xbf16>

  return
}

// Perform each test with SVE vector lengths 128 bits and 256 bits (i.e. VSCALEs
// 1 and 2, respectively). The vector length is set via the `setArmVLBits`
// function. The effect of setting a different vector length is that the tests
// allocate and operate on different sized buffers (see `prepare<X>TestData`
// functions).

func.func @main() {
  %c128 = arith.constant 128 : i32
  %c256 = arith.constant 256 : i32

  func.call @setArmVLBits(%c128) : (i32) -> ()
  func.call @test_bfmmla() : () -> ()

  func.call @setArmVLBits(%c256) : (i32) -> ()
  func.call @test_bfmmla() : () -> ()

  return
}

func.func private @setArmVLBits(%bits : i32)
func.func private @printMemrefF32(%ptr : memref<*xf32>)
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
module {
  func.func private @prepareAccTestData(%arg0: vector<4x4xf32>) -> memref<4x?xf32> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %vscale = vector.vscale
    %c4_vscale = arith.muli %c4, %vscale : index
    %alloc = memref.alloc(%c4_vscale) : memref<4x?xf32>
    scf.for %arg1 = %c0 to %c4_vscale step %c4 {
      vector.transfer_write %arg0, %alloc[%c0, %arg1] {in_bounds = [true, true]} : vector<4x4xf32>, memref<4x?xf32>
    }
    return %alloc : memref<4x?xf32>
  }
  func.func private @prepareLHSTestData(%arg0: vector<4x4xbf16>) -> memref<4x4xbf16> {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<4x4xbf16>
    vector.transfer_write %arg0, %alloc[%c0, %c0] {in_bounds = [true, true]} : vector<4x4xbf16>, memref<4x4xbf16>
    return %alloc : memref<4x4xbf16>
  }
  func.func private @prepareRHSTestData(%arg0: vector<4x4xbf16>) -> memref<?xbf16> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %vscale = vector.vscale
    %c4_vscale = arith.muli %c4, %vscale : index
    %alloc = memref.alloc(%c4_vscale) : memref<?x4xbf16>
    scf.for %arg1 = %c0 to %c4_vscale step %c4 {
      vector.transfer_write %arg0, %alloc[%arg1, %c0] {in_bounds = [true, true]} : vector<4x4xbf16>, memref<?x4xbf16>
    }
    %collapse_shape = memref.collapse_shape %alloc [[0, 1]] : memref<?x4xbf16> into memref<?xbf16>
    return %collapse_shape : memref<?xbf16>
  }
  func.func @test_bfmmla() {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 0.000000e+00 : bf16
    %cst_1 = arith.constant dense<[[0.699999988, 1.000000e+00, -1.000000e-01, 1.800000e+00], [-5.000000e-01, 0.899999976, 0.699999988, -0.699999988], [5.000000e-01, -1.300000e+00, -2.200000e+00, 1.000000e-01], [-0.699999988, 1.000000e+00, 1.700000e+00, -1.000000e+00]]> : vector<4x4xf32>
    %0 = call @prepareAccTestData(%cst_1) : (vector<4x4xf32>) -> memref<4x?xf32>
    %1 = vector.transfer_read %0[%c0, %c0], %cst {in_bounds = [true, true]} : memref<4x?xf32>, vector<4x[4]xf32>
    %cst_2 = arith.constant dense<[[1.000980e-01, 6.992180e-01, -8.984370e-01, 1.296880e+00], [-1.601560e+00, 6.992180e-01, -3.007810e-01, -3.007810e-01], [-4.003910e-01, 6.015630e-01, 8.007810e-01, -5.000000e-01], [-6.015630e-01, -1.000000e+00, -1.000000e+00, -1.000000e+00]]> : vector<4x4xbf16>
    %2 = call @prepareLHSTestData(%cst_2) : (vector<4x4xbf16>) -> memref<4x4xbf16>
    %3 = vector.transfer_read %2[%c0, %c0], %cst_0 {in_bounds = [true, true]} : memref<4x4xbf16>, vector<4x4xbf16>
    %cst_3 = arith.constant dense<[[6.015630e-01, 1.296880e+00, 1.000980e-01, -8.984370e-01], [5.000000e-01, 1.601560e+00, 1.796880e+00, 1.601560e+00], [-2.001950e-01, 4.003910e-01, 1.000000e+00, 4.003910e-01], [-1.296880e+00, -2.001950e-01, -2.203130e+00, 3.007810e-01]]> : vector<4x4xbf16>
    %4 = call @prepareRHSTestData(%cst_3) : (vector<4x4xbf16>) -> memref<?xbf16>
    %5 = vector.transfer_read %4[%c0], %cst_0 {in_bounds = [true]} : memref<?xbf16>, vector<[16]xbf16>
    %6 = vector.shape_cast %5 : vector<[16]xbf16> to vector<[4]x4xbf16>
    %7 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"], kind = #vector.kind<add>} %3, %6, %1 : vector<4x4xbf16>, vector<[4]x4xbf16> into vector<4x[4]xf32>
    vector.print str "Result(BFMMLA):\0A"
    %8 = vector.extract %7[0] : vector<[4]xf32> from vector<4x[4]xf32>
    %9 = vector.extract %7[1] : vector<[4]xf32> from vector<4x[4]xf32>
    %10 = vector.extract %7[2] : vector<[4]xf32> from vector<4x[4]xf32>
    %11 = vector.extract %7[3] : vector<[4]xf32> from vector<4x[4]xf32>
    vector.print %8 : vector<[4]xf32>
    vector.print %9 : vector<[4]xf32>
    vector.print %10 : vector<[4]xf32>
    vector.print %11 : vector<[4]xf32>
    memref.dealloc %0 : memref<4x?xf32>
    memref.dealloc %2 : memref<4x4xbf16>
    memref.dealloc %4 : memref<?xbf16>
    return
  }
  func.func @main() {
    %c128_i32 = arith.constant 128 : i32
    %c256_i32 = arith.constant 256 : i32
    call @setArmVLBits(%c128_i32) : (i32) -> ()
    call @test_bfmmla() : () -> ()
    call @setArmVLBits(%c256_i32) : (i32) -> ()
    call @test_bfmmla() : () -> ()
    return
  }
  func.func private @setArmVLBits(i32)
  func.func private @printMemrefF32(memref<*xf32>)
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d2)>
#map3 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map4 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x4xf32>) -> memref<4x?xf32>, sym_name = "prepareAccTestData", sym_visibility = "private"}> ({
  ^bb0(%arg3: vector<4x4xf32>):
    %29 = "arith.constant"() <{value = 0 : index}> : () -> index
    %30 = "arith.constant"() <{value = 1 : index}> : () -> index
    %31 = "arith.constant"() <{value = 4 : index}> : () -> index
    %32 = "vector.vscale"() : () -> index
    %33 = "arith.muli"(%31, %32) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %34 = "memref.alloc"(%33) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<4x?xf32>
    "scf.for"(%29, %33, %31) ({
    ^bb0(%arg4: index):
      "vector.transfer_write"(%arg3, %34, %29, %arg4) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xf32>, memref<4x?xf32>, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"(%34) : (memref<4x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x4xbf16>) -> memref<4x4xbf16>, sym_name = "prepareLHSTestData", sym_visibility = "private"}> ({
  ^bb0(%arg2: vector<4x4xbf16>):
    %27 = "arith.constant"() <{value = 0 : index}> : () -> index
    %28 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4x4xbf16>
    "vector.transfer_write"(%arg2, %28, %27, %27) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xbf16>, memref<4x4xbf16>, index, index) -> ()
    "func.return"(%28) : (memref<4x4xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x4xbf16>) -> memref<?xbf16>, sym_name = "prepareRHSTestData", sym_visibility = "private"}> ({
  ^bb0(%arg0: vector<4x4xbf16>):
    %20 = "arith.constant"() <{value = 0 : index}> : () -> index
    %21 = "arith.constant"() <{value = 1 : index}> : () -> index
    %22 = "arith.constant"() <{value = 4 : index}> : () -> index
    %23 = "vector.vscale"() : () -> index
    %24 = "arith.muli"(%22, %23) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %25 = "memref.alloc"(%24) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?x4xbf16>
    "scf.for"(%20, %24, %22) ({
    ^bb0(%arg1: index):
      "vector.transfer_write"(%arg0, %25, %arg1, %20) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xbf16>, memref<?x4xbf16>, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %26 = "memref.collapse_shape"(%25) <{reassociation = [[0, 1]]}> : (memref<?x4xbf16>) -> memref<?xbf16>
    "func.return"(%26) : (memref<?xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_bfmmla"}> ({
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 0.000000e+00 : bf16}> : () -> bf16
    %5 = "arith.constant"() <{value = dense<[[0.699999988, 1.000000e+00, -1.000000e-01, 1.800000e+00], [-5.000000e-01, 0.899999976, 0.699999988, -0.699999988], [5.000000e-01, -1.300000e+00, -2.200000e+00, 1.000000e-01], [-0.699999988, 1.000000e+00, 1.700000e+00, -1.000000e+00]]> : vector<4x4xf32>}> : () -> vector<4x4xf32>
    %6 = "func.call"(%5) <{callee = @prepareAccTestData}> : (vector<4x4xf32>) -> memref<4x?xf32>
    %7 = "vector.transfer_read"(%6, %2, %2, %3) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x?xf32>, index, index, f32) -> vector<4x[4]xf32>
    %8 = "arith.constant"() <{value = dense<[[1.000980e-01, 6.992180e-01, -8.984370e-01, 1.296880e+00], [-1.601560e+00, 6.992180e-01, -3.007810e-01, -3.007810e-01], [-4.003910e-01, 6.015630e-01, 8.007810e-01, -5.000000e-01], [-6.015630e-01, -1.000000e+00, -1.000000e+00, -1.000000e+00]]> : vector<4x4xbf16>}> : () -> vector<4x4xbf16>
    %9 = "func.call"(%8) <{callee = @prepareLHSTestData}> : (vector<4x4xbf16>) -> memref<4x4xbf16>
    %10 = "vector.transfer_read"(%9, %2, %2, %4) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x4xbf16>, index, index, bf16) -> vector<4x4xbf16>
    %11 = "arith.constant"() <{value = dense<[[6.015630e-01, 1.296880e+00, 1.000980e-01, -8.984370e-01], [5.000000e-01, 1.601560e+00, 1.796880e+00, 1.601560e+00], [-2.001950e-01, 4.003910e-01, 1.000000e+00, 4.003910e-01], [-1.296880e+00, -2.001950e-01, -2.203130e+00, 3.007810e-01]]> : vector<4x4xbf16>}> : () -> vector<4x4xbf16>
    %12 = "func.call"(%11) <{callee = @prepareRHSTestData}> : (vector<4x4xbf16>) -> memref<?xbf16>
    %13 = "vector.transfer_read"(%12, %2, %4) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<?xbf16>, index, bf16) -> vector<[16]xbf16>
    %14 = "vector.shape_cast"(%13) : (vector<[16]xbf16>) -> vector<[4]x4xbf16>
    %15 = "vector.contract"(%10, %14, %7) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map2, #map3, #map4], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<4x4xbf16>, vector<[4]x4xbf16>, vector<4x[4]xf32>) -> vector<4x[4]xf32>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Result(BFMMLA):\0A"}> : () -> ()
    %16 = "vector.extract"(%15) <{static_position = array<i64: 0>}> : (vector<4x[4]xf32>) -> vector<[4]xf32>
    %17 = "vector.extract"(%15) <{static_position = array<i64: 1>}> : (vector<4x[4]xf32>) -> vector<[4]xf32>
    %18 = "vector.extract"(%15) <{static_position = array<i64: 2>}> : (vector<4x[4]xf32>) -> vector<[4]xf32>
    %19 = "vector.extract"(%15) <{static_position = array<i64: 3>}> : (vector<4x[4]xf32>) -> vector<[4]xf32>
    "vector.print"(%16) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xf32>) -> ()
    "vector.print"(%17) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xf32>) -> ()
    "vector.print"(%18) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xf32>) -> ()
    "vector.print"(%19) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xf32>) -> ()
    "memref.dealloc"(%6) : (memref<4x?xf32>) -> ()
    "memref.dealloc"(%9) : (memref<4x4xbf16>) -> ()
    "memref.dealloc"(%12) : (memref<?xbf16>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 128 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 256 : i32}> : () -> i32
    "func.call"(%0) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_bfmmla}> : () -> ()
    "func.call"(%1) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_bfmmla}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "setArmVLBits", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_6 {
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
        accept vector_dialect_cover_7 {
            input: r#"// DEFINE: %{compile} = mlir-opt %s \
// DEFINE:   --arm-sve-legalize-vector-storage --convert-vector-to-scf --convert-scf-to-cf  --convert-vector-to-llvm='enable-arm-sve' \
// DEFINE:   --expand-strided-metadata    --lower-affine --convert-to-llvm --finalize-memref-to-llvm  --reconcile-unrealized-casts \
// DEFINE: -o %t

// DEFINE: %{entry_point} = main

// DEFINE: %{run} = %mcr_aarch64_cmd %t -e %{entry_point} -entry-point-result=void  --march=aarch64 --mattr="+sve" \
// DEFINE:    -shared-libs=%mlir_runner_utils,%mlir_c_runner_utils,%native_mlir_arm_runner_utils


// Test the transfer_read with vector type with a non-trailing scalable
// dimension as transformed by the pattern LegalizeTransferRead.

func.func @transfer_read_scalable_non_trailing(%M : memref<?x8xi8>) attributes {no_inline} {
  // Read an LLVM-illegal vector
  %c0 = arith.constant 0 : index
  %c0_i8 = arith.constant 0 : i8
  %A = vector.transfer_read %M[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<?x8xi8>, vector<[4]x8xi8>

  // Print the vector, for verification.
  %B = vector.shape_cast %A : vector<[4]x8xi8> to vector<[32]xi8>
  func.call @printVec(%B) : (vector<[32]xi8>) -> ()

  return
}

func.func @main() {

  %c0 = arith.constant 0 : index

// Prepare an 8x8 buffer with test data. The test performs two reads
// of a [4]x8 vector from the buffer. One read, with vector length 128 bits,
// reads the first half the buffer. The other read, with vector length
// 256 bits, reads the entire buffer.
  %T = arith.constant dense<[[11, 12, 13, 14, 15, 16, 17, 18],
                             [21, 22, 23, 24, 25, 26, 27, 28],
                             [31, 32, 33, 34, 35, 36, 37, 38],
                             [41, 42, 43, 44, 45, 46, 47, 48],
                             [51, 52, 53, 54, 55, 56, 57, 58],
                             [61, 62, 63, 64, 65, 66, 67, 68],
                             [71, 72, 73, 74, 75, 76, 77, 78],
                             [81, 82, 83, 84, 85, 86, 87, 88]]> : vector<8x8xi8>

  %M = memref.alloca() : memref<8x8xi8>
  vector.transfer_write %T, %M[%c0, %c0] : vector<8x8xi8>, memref<8x8xi8>
  %MM = memref.cast %M : memref<8x8xi8> to memref<?x8xi8>

  vector.print str "Result(VL128):\n"
  %c128 = arith.constant 128 : i32
  func.call @setArmVLBits(%c128) : (i32) -> ()
  func.call @transfer_read_scalable_non_trailing(%MM) : (memref<?x8xi8>) -> ()

  vector.print str "Result(VL256):\n"
  %c256 = arith.constant 256 : i32
  func.call @setArmVLBits(%c256) : (i32) -> ()
  func.call @transfer_read_scalable_non_trailing(%MM) : (memref<?x8xi8>) -> ()

  return
}

func.func private @printVec(%v : vector<[32]xi8>) {
  %v0 = vector.scalable.extract %v[0] : vector<[16]xi8> from vector<[32]xi8>
  %v1 = vector.scalable.extract %v[16] : vector<[16]xi8> from vector<[32]xi8>
  vector.print %v0 : vector<[16]xi8>
  vector.print %v1 : vector<[16]xi8>
  return
}

func.func private @setArmVLBits(%bits : i32)
"#,
            custom: r#"module {
  func.func @transfer_read_scalable_non_trailing(%arg0: memref<?x8xi8>) attributes {no_inline} {
    %c0 = arith.constant 0 : index
    %c0_i8 = arith.constant 0 : i8
    %0 = vector.transfer_read %arg0[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<?x8xi8>, vector<[4]x8xi8>
    %1 = vector.shape_cast %0 : vector<[4]x8xi8> to vector<[32]xi8>
    call @printVec(%1) : (vector<[32]xi8>) -> ()
    return
  }
  func.func @main() {
    %c0 = arith.constant 0 : index
    %cst = arith.constant dense<[[11, 12, 13, 14, 15, 16, 17, 18], [21, 22, 23, 24, 25, 26, 27, 28], [31, 32, 33, 34, 35, 36, 37, 38], [41, 42, 43, 44, 45, 46, 47, 48], [51, 52, 53, 54, 55, 56, 57, 58], [61, 62, 63, 64, 65, 66, 67, 68], [71, 72, 73, 74, 75, 76, 77, 78], [81, 82, 83, 84, 85, 86, 87, 88]]> : vector<8x8xi8>
    %alloca = memref.alloca() : memref<8x8xi8>
    vector.transfer_write %cst, %alloca[%c0, %c0] : vector<8x8xi8>, memref<8x8xi8>
    %cast = memref.cast %alloca : memref<8x8xi8> to memref<?x8xi8>
    vector.print str "Result(VL128):\0A"
    %c128_i32 = arith.constant 128 : i32
    call @setArmVLBits(%c128_i32) : (i32) -> ()
    call @transfer_read_scalable_non_trailing(%cast) : (memref<?x8xi8>) -> ()
    vector.print str "Result(VL256):\0A"
    %c256_i32 = arith.constant 256 : i32
    call @setArmVLBits(%c256_i32) : (i32) -> ()
    call @transfer_read_scalable_non_trailing(%cast) : (memref<?x8xi8>) -> ()
    return
  }
  func.func private @printVec(%arg0: vector<[32]xi8>) {
    %0 = vector.scalable.extract %arg0[0] : vector<[16]xi8> from vector<[32]xi8>
    %1 = vector.scalable.extract %arg0[16] : vector<[16]xi8> from vector<[32]xi8>
    vector.print %0 : vector<[16]xi8>
    vector.print %1 : vector<[16]xi8>
    return
  }
  func.func private @setArmVLBits(i32)
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?x8xi8>) -> (), no_inline, sym_name = "transfer_read_scalable_non_trailing"}> ({
  ^bb0(%arg1: memref<?x8xi8>):
    %8 = "arith.constant"() <{value = 0 : index}> : () -> index
    %9 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %10 = "vector.transfer_read"(%arg1, %8, %8, %9) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<?x8xi8>, index, index, i8) -> vector<[4]x8xi8>
    %11 = "vector.shape_cast"(%10) : (vector<[4]x8xi8>) -> vector<[32]xi8>
    "func.call"(%11) <{callee = @printVec}> : (vector<[32]xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "arith.constant"() <{value = dense<[[11, 12, 13, 14, 15, 16, 17, 18], [21, 22, 23, 24, 25, 26, 27, 28], [31, 32, 33, 34, 35, 36, 37, 38], [41, 42, 43, 44, 45, 46, 47, 48], [51, 52, 53, 54, 55, 56, 57, 58], [61, 62, 63, 64, 65, 66, 67, 68], [71, 72, 73, 74, 75, 76, 77, 78], [81, 82, 83, 84, 85, 86, 87, 88]]> : vector<8x8xi8>}> : () -> vector<8x8xi8>
    %4 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<8x8xi8>
    "vector.transfer_write"(%3, %4, %2, %2) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<8x8xi8>, memref<8x8xi8>, index, index) -> ()
    %5 = "memref.cast"(%4) : (memref<8x8xi8>) -> memref<?x8xi8>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Result(VL128):\0A"}> : () -> ()
    %6 = "arith.constant"() <{value = 128 : i32}> : () -> i32
    "func.call"(%6) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"(%5) <{callee = @transfer_read_scalable_non_trailing}> : (memref<?x8xi8>) -> ()
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Result(VL256):\0A"}> : () -> ()
    %7 = "arith.constant"() <{value = 256 : i32}> : () -> i32
    "func.call"(%7) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"(%5) <{callee = @transfer_read_scalable_non_trailing}> : (memref<?x8xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<[32]xi8>) -> (), sym_name = "printVec", sym_visibility = "private"}> ({
  ^bb0(%arg0: vector<[32]xi8>):
    %0 = "vector.scalable.extract"(%arg0) <{pos = 0 : i64}> : (vector<[32]xi8>) -> vector<[16]xi8>
    %1 = "vector.scalable.extract"(%arg0) <{pos = 16 : i64}> : (vector<[32]xi8>) -> vector<[16]xi8>
    "vector.print"(%0) <{punctuation = #vector.punctuation<newline>}> : (vector<[16]xi8>) -> ()
    "vector.print"(%1) <{punctuation = #vector.punctuation<newline>}> : (vector<[16]xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "setArmVLBits", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_8 {
            input: r#"// DEFINE: %{opts} =
// DEFINE: %{entry} = main
// DEFINE: %{compile} = mlir-opt %s \
// DEFINE:   -test-lower-to-arm-sme=%{opts} -test-lower-to-llvm -o %t
// DEFINE: %{run} = %mcr_aarch64_cmd %t \
// DEFINE:   -march=aarch64 -mattr=+sve,+sme \
// DEFINE:   -e %{entry} -entry-point-result=void \
// DEFINE:   -shared-libs=%native_mlir_runner_utils,%native_mlir_c_runner_utils,%native_mlir_arm_runner_utils,%native_arm_sme_abi_shlib



// Check result is the same when outerproducts are not combined into widening
// variant.

// REDEFINE: %{opts} = fuse-outer-products=false

func.func @main() {
  %c128 = arith.constant 128 : i32
  func.call @setArmSVLBits(%c128) : (i32) -> ()

  func.call @test_outerproduct_f16f16f32() : () -> ()

  // TODO: A bug in QEMU causes masked FMOPAs to hang [1]. Should be fixed in
  // 8.2.0, this test currently isn't run, once this version is available in CI
  // it can be run. The output without check lines in the function are correct
  // and have been verified on a version with the fix.
  // [1] https://gitlab.com/qemu-project/qemu/-/issues/1985
  //func.call @test_masked_outerproduct_f16f16f32() : () -> ()

  return
}

func.func @test_outerproduct_f16f16f32() {
  %undef = llvm.mlir.undef : vector<[4]xf16>

  %a0_data = arith.constant dense<[0., 2., 4., 6.]> : vector<4xf16>
  %b0_data = arith.constant dense<[1., 3., 5., 7.]> : vector<4xf16>
  %a1_data = arith.constant dense<[8., 10., 12., 14.]> : vector<4xf16>
  %b1_data = arith.constant dense<[9., 11., 13., 15.]> : vector<4xf16>

  %a0 = vector.scalable.insert %a0_data, %undef[0] : vector<4xf16> into vector<[4]xf16>
  %b0 = vector.scalable.insert %b0_data, %undef[0] : vector<4xf16> into vector<[4]xf16>
  %a1 = vector.scalable.insert %a1_data, %undef[0] : vector<4xf16> into vector<[4]xf16>
  %b1 = vector.scalable.insert %b1_data, %undef[0] : vector<4xf16> into vector<[4]xf16>

  %a0_ext = arith.extf %a0 : vector<[4]xf16> to vector<[4]xf32>
  %b0_ext = arith.extf %b0 : vector<[4]xf16> to vector<[4]xf32>
  %a1_ext = arith.extf %a1 : vector<[4]xf16> to vector<[4]xf32>
  %b1_ext = arith.extf %b1 : vector<[4]xf16> to vector<[4]xf32>

  %acc = arith.constant dense<7.0> : vector<[4]x[4]xf32>
  %0 = vector.outerproduct %a0_ext, %b0_ext, %acc : vector<[4]xf32>, vector<[4]xf32>
  %1 = vector.outerproduct %a1_ext, %b1_ext, %0 : vector<[4]xf32>, vector<[4]xf32>

  vector.print %1 : vector<[4]x[4]xf32>

  return
}

func.func @test_masked_outerproduct_f16f16f32() {
  %undef = llvm.mlir.undef : vector<[4]xf16>

  %a0_data = arith.constant dense<[0., 2., 4., 6.]> : vector<4xf16>
  %b0_data = arith.constant dense<[1., 3., 5., 7.]> : vector<4xf16>
  %a1_data = arith.constant dense<[8., 10., 12., 14.]> : vector<4xf16>
  %b1_data = arith.constant dense<[9., 11., 13., 15.]> : vector<4xf16>

  %a0 = vector.scalable.insert %a0_data, %undef[0] : vector<4xf16> into vector<[4]xf16>
  %b0 = vector.scalable.insert %b0_data, %undef[0] : vector<4xf16> into vector<[4]xf16>
  %a1 = vector.scalable.insert %a1_data, %undef[0] : vector<4xf16> into vector<[4]xf16>
  %b1 = vector.scalable.insert %b1_data, %undef[0] : vector<4xf16> into vector<[4]xf16>

  %a0_ext = arith.extf %a0 : vector<[4]xf16> to vector<[4]xf32>
  %b0_ext = arith.extf %b0 : vector<[4]xf16> to vector<[4]xf32>
  %a1_ext = arith.extf %a1 : vector<[4]xf16> to vector<[4]xf32>
  %b1_ext = arith.extf %b1 : vector<[4]xf16> to vector<[4]xf32>

  %acc = arith.constant dense<7.0> : vector<[4]x[4]xf32>

  %c2 = arith.constant 2 : index
  %c3 = arith.constant 3 : index
  %mask0 = vector.create_mask %c2, %c3 : vector<[4]x[4]xi1>
  %mask1 = vector.create_mask %c3, %c2 : vector<[4]x[4]xi1>

  %0 = vector.mask %mask0 {
    vector.outerproduct %a0_ext, %b0_ext, %acc : vector<[4]xf32>, vector<[4]xf32>
  } : vector<[4]x[4]xi1> -> vector<[4]x[4]xf32>

  %1 = vector.mask %mask1 {
    vector.outerproduct %a1_ext, %b1_ext, %0 : vector<[4]xf32>, vector<[4]xf32>
  } : vector<[4]x[4]xi1> -> vector<[4]x[4]xf32>

  // TODO: CHECK these lines once QEMU is fixed.
  // (  79,  95,  7, 7 )
  // (  99, 123, 17, 7 )
  // ( 115, 139,  7, 7 )
  // (   7,   7,  7, 7 )
  vector.print %1 : vector<[4]x[4]xf32>

  return
}

func.func private @setArmSVLBits(%bits : i32)
"#,
            custom: r#"module {
  func.func @main() {
    %c128_i32 = arith.constant 128 : i32
    call @setArmSVLBits(%c128_i32) : (i32) -> ()
    call @test_outerproduct_f16f16f32() : () -> ()
    return
  }
  func.func @test_outerproduct_f16f16f32() {
    %0 = llvm.mlir.undef : vector<[4]xf16>
    %cst = arith.constant dense<[0.000000e+00, 2.000000e+00, 4.000000e+00, 6.000000e+00]> : vector<4xf16>
    %cst_0 = arith.constant dense<[1.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00]> : vector<4xf16>
    %cst_1 = arith.constant dense<[8.000000e+00, 1.000000e+01, 1.200000e+01, 1.400000e+01]> : vector<4xf16>
    %cst_2 = arith.constant dense<[9.000000e+00, 1.100000e+01, 1.300000e+01, 1.500000e+01]> : vector<4xf16>
    %1 = vector.scalable.insert %cst, %0[0] : vector<4xf16> into vector<[4]xf16>
    %2 = vector.scalable.insert %cst_0, %0[0] : vector<4xf16> into vector<[4]xf16>
    %3 = vector.scalable.insert %cst_1, %0[0] : vector<4xf16> into vector<[4]xf16>
    %4 = vector.scalable.insert %cst_2, %0[0] : vector<4xf16> into vector<[4]xf16>
    %5 = arith.extf %1 : vector<[4]xf16> to vector<[4]xf32>
    %6 = arith.extf %2 : vector<[4]xf16> to vector<[4]xf32>
    %7 = arith.extf %3 : vector<[4]xf16> to vector<[4]xf32>
    %8 = arith.extf %4 : vector<[4]xf16> to vector<[4]xf32>
    %cst_3 = arith.constant dense<7.000000e+00> : vector<[4]x[4]xf32>
    %9 = vector.outerproduct %5, %6, %cst_3 {kind = #vector.kind<add>} : vector<[4]xf32>, vector<[4]xf32>
    %10 = vector.outerproduct %7, %8, %9 {kind = #vector.kind<add>} : vector<[4]xf32>, vector<[4]xf32>
    vector.print %10 : vector<[4]x[4]xf32>
    return
  }
  func.func @test_masked_outerproduct_f16f16f32() {
    %0 = llvm.mlir.undef : vector<[4]xf16>
    %cst = arith.constant dense<[0.000000e+00, 2.000000e+00, 4.000000e+00, 6.000000e+00]> : vector<4xf16>
    %cst_0 = arith.constant dense<[1.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00]> : vector<4xf16>
    %cst_1 = arith.constant dense<[8.000000e+00, 1.000000e+01, 1.200000e+01, 1.400000e+01]> : vector<4xf16>
    %cst_2 = arith.constant dense<[9.000000e+00, 1.100000e+01, 1.300000e+01, 1.500000e+01]> : vector<4xf16>
    %1 = vector.scalable.insert %cst, %0[0] : vector<4xf16> into vector<[4]xf16>
    %2 = vector.scalable.insert %cst_0, %0[0] : vector<4xf16> into vector<[4]xf16>
    %3 = vector.scalable.insert %cst_1, %0[0] : vector<4xf16> into vector<[4]xf16>
    %4 = vector.scalable.insert %cst_2, %0[0] : vector<4xf16> into vector<[4]xf16>
    %5 = arith.extf %1 : vector<[4]xf16> to vector<[4]xf32>
    %6 = arith.extf %2 : vector<[4]xf16> to vector<[4]xf32>
    %7 = arith.extf %3 : vector<[4]xf16> to vector<[4]xf32>
    %8 = arith.extf %4 : vector<[4]xf16> to vector<[4]xf32>
    %cst_3 = arith.constant dense<7.000000e+00> : vector<[4]x[4]xf32>
    %c2 = arith.constant 2 : index
    %c3 = arith.constant 3 : index
    %9 = vector.create_mask %c2, %c3 : vector<[4]x[4]xi1>
    %10 = vector.create_mask %c3, %c2 : vector<[4]x[4]xi1>
    %11 = vector.mask %9 { vector.outerproduct %5, %6, %cst_3 {kind = #vector.kind<add>} : vector<[4]xf32>, vector<[4]xf32> } : vector<[4]x[4]xi1> -> vector<[4]x[4]xf32>
    %12 = vector.mask %10 { vector.outerproduct %7, %8, %11 {kind = #vector.kind<add>} : vector<[4]xf32>, vector<[4]xf32> } : vector<[4]x[4]xi1> -> vector<[4]x[4]xf32>
    vector.print %12 : vector<[4]x[4]xf32>
    return
  }
  func.func private @setArmSVLBits(i32)
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %38 = "arith.constant"() <{value = 128 : i32}> : () -> i32
    "func.call"(%38) <{callee = @setArmSVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_outerproduct_f16f16f32}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_outerproduct_f16f16f32"}> ({
    %22 = "llvm.mlir.undef"() : () -> vector<[4]xf16>
    %23 = "arith.constant"() <{value = dense<[0.000000e+00, 2.000000e+00, 4.000000e+00, 6.000000e+00]> : vector<4xf16>}> : () -> vector<4xf16>
    %24 = "arith.constant"() <{value = dense<[1.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00]> : vector<4xf16>}> : () -> vector<4xf16>
    %25 = "arith.constant"() <{value = dense<[8.000000e+00, 1.000000e+01, 1.200000e+01, 1.400000e+01]> : vector<4xf16>}> : () -> vector<4xf16>
    %26 = "arith.constant"() <{value = dense<[9.000000e+00, 1.100000e+01, 1.300000e+01, 1.500000e+01]> : vector<4xf16>}> : () -> vector<4xf16>
    %27 = "vector.scalable.insert"(%23, %22) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %28 = "vector.scalable.insert"(%24, %22) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %29 = "vector.scalable.insert"(%25, %22) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %30 = "vector.scalable.insert"(%26, %22) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %31 = "arith.extf"(%27) : (vector<[4]xf16>) -> vector<[4]xf32>
    %32 = "arith.extf"(%28) : (vector<[4]xf16>) -> vector<[4]xf32>
    %33 = "arith.extf"(%29) : (vector<[4]xf16>) -> vector<[4]xf32>
    %34 = "arith.extf"(%30) : (vector<[4]xf16>) -> vector<[4]xf32>
    %35 = "arith.constant"() <{value = dense<7.000000e+00> : vector<[4]x[4]xf32>}> : () -> vector<[4]x[4]xf32>
    %36 = "vector.outerproduct"(%31, %32, %35) <{kind = #vector.kind<add>}> : (vector<[4]xf32>, vector<[4]xf32>, vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
    %37 = "vector.outerproduct"(%33, %34, %36) <{kind = #vector.kind<add>}> : (vector<[4]xf32>, vector<[4]xf32>, vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
    "vector.print"(%37) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]x[4]xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_masked_outerproduct_f16f16f32"}> ({
    %0 = "llvm.mlir.undef"() : () -> vector<[4]xf16>
    %1 = "arith.constant"() <{value = dense<[0.000000e+00, 2.000000e+00, 4.000000e+00, 6.000000e+00]> : vector<4xf16>}> : () -> vector<4xf16>
    %2 = "arith.constant"() <{value = dense<[1.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00]> : vector<4xf16>}> : () -> vector<4xf16>
    %3 = "arith.constant"() <{value = dense<[8.000000e+00, 1.000000e+01, 1.200000e+01, 1.400000e+01]> : vector<4xf16>}> : () -> vector<4xf16>
    %4 = "arith.constant"() <{value = dense<[9.000000e+00, 1.100000e+01, 1.300000e+01, 1.500000e+01]> : vector<4xf16>}> : () -> vector<4xf16>
    %5 = "vector.scalable.insert"(%1, %0) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %6 = "vector.scalable.insert"(%2, %0) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %7 = "vector.scalable.insert"(%3, %0) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %8 = "vector.scalable.insert"(%4, %0) <{pos = 0 : i64}> : (vector<4xf16>, vector<[4]xf16>) -> vector<[4]xf16>
    %9 = "arith.extf"(%5) : (vector<[4]xf16>) -> vector<[4]xf32>
    %10 = "arith.extf"(%6) : (vector<[4]xf16>) -> vector<[4]xf32>
    %11 = "arith.extf"(%7) : (vector<[4]xf16>) -> vector<[4]xf32>
    %12 = "arith.extf"(%8) : (vector<[4]xf16>) -> vector<[4]xf32>
    %13 = "arith.constant"() <{value = dense<7.000000e+00> : vector<[4]x[4]xf32>}> : () -> vector<[4]x[4]xf32>
    %14 = "arith.constant"() <{value = 2 : index}> : () -> index
    %15 = "arith.constant"() <{value = 3 : index}> : () -> index
    %16 = "vector.create_mask"(%14, %15) : (index, index) -> vector<[4]x[4]xi1>
    %17 = "vector.create_mask"(%15, %14) : (index, index) -> vector<[4]x[4]xi1>
    %18 = "vector.mask"(%16) ({
      %21 = "vector.outerproduct"(%9, %10, %13) <{kind = #vector.kind<add>}> : (vector<[4]xf32>, vector<[4]xf32>, vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
      "vector.yield"(%21) : (vector<[4]x[4]xf32>) -> ()
    }) : (vector<[4]x[4]xi1>) -> vector<[4]x[4]xf32>
    %19 = "vector.mask"(%17) ({
      %20 = "vector.outerproduct"(%11, %12, %18) <{kind = #vector.kind<add>}> : (vector<[4]xf32>, vector<[4]xf32>, vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
      "vector.yield"(%20) : (vector<[4]x[4]xf32>) -> ()
    }) : (vector<[4]x[4]xi1>) -> vector<[4]x[4]xf32>
    "vector.print"(%19) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]x[4]xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "setArmSVLBits", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_9 {
            input: r#"func.func @entry() {
  %f1 = arith.constant 1.0: f32
  %f2 = arith.constant 2.0: f32
  %f3 = arith.constant 3.0: f32
  %f4 = arith.constant 4.0: f32
  %f5 = arith.constant 5.0: f32
  %f6 = arith.constant 6.0: f32

  // Construct test vector.
  %0 = vector.broadcast %f1 : f32 to vector<3x2xf32>
  %1 = vector.insert %f2, %0[0, 1] : f32 into vector<3x2xf32>
  %2 = vector.insert %f3, %1[1, 0] : f32 into vector<3x2xf32>
  %3 = vector.insert %f4, %2[1, 1] : f32 into vector<3x2xf32>
  %4 = vector.insert %f5, %3[2, 0] : f32 into vector<3x2xf32>
  %x = vector.insert %f6, %4[2, 1] : f32 into vector<3x2xf32>
  vector.print %x : vector<3x2xf32>

  %y = vector.broadcast %f6 : f32 to vector<2xf32>
  %z = vector.broadcast %f6 : f32 to vector<3xf32>
  // Scan
  %a:2 = vector.scan <add>, %x, %y {inclusive = true, reduction_dim = 0} :
    vector<3x2xf32>, vector<2xf32>
  %b:2 = vector.scan <add>, %x, %z {inclusive = true, reduction_dim = 1} :
    vector<3x2xf32>, vector<3xf32>
  %c:2 = vector.scan <add>, %x, %y {inclusive = false, reduction_dim = 0} :
    vector<3x2xf32>, vector<2xf32>
  %d:2 = vector.scan <add>, %x, %z {inclusive = false, reduction_dim = 1} :
    vector<3x2xf32>, vector<3xf32>

  vector.print %a#0 : vector<3x2xf32>
  vector.print %a#1 : vector<2xf32>
  vector.print %b#0 : vector<3x2xf32>
  vector.print %b#1 : vector<3xf32>
  vector.print %c#0 : vector<3x2xf32>
  vector.print %c#1 : vector<2xf32>
  vector.print %d#0 : vector<3x2xf32>
  vector.print %d#1 : vector<3xf32>

  return
}
"#,
            custom: r#"module {
  func.func @entry() {
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 2.000000e+00 : f32
    %cst_1 = arith.constant 3.000000e+00 : f32
    %cst_2 = arith.constant 4.000000e+00 : f32
    %cst_3 = arith.constant 5.000000e+00 : f32
    %cst_4 = arith.constant 6.000000e+00 : f32
    %0 = vector.broadcast %cst : f32 to vector<3x2xf32>
    %1 = vector.insert %cst_0, %0 [0, 1] : f32 into vector<3x2xf32>
    %2 = vector.insert %cst_1, %1 [1, 0] : f32 into vector<3x2xf32>
    %3 = vector.insert %cst_2, %2 [1, 1] : f32 into vector<3x2xf32>
    %4 = vector.insert %cst_3, %3 [2, 0] : f32 into vector<3x2xf32>
    %5 = vector.insert %cst_4, %4 [2, 1] : f32 into vector<3x2xf32>
    vector.print %5 : vector<3x2xf32>
    %6 = vector.broadcast %cst_4 : f32 to vector<2xf32>
    %7 = vector.broadcast %cst_4 : f32 to vector<3xf32>
    %dest, %accumulated_value = vector.scan <add>, %5, %6 {inclusive = true, reduction_dim = 0 : i64} : vector<3x2xf32>, vector<2xf32>
    %dest_5, %accumulated_value_6 = vector.scan <add>, %5, %7 {inclusive = true, reduction_dim = 1 : i64} : vector<3x2xf32>, vector<3xf32>
    %dest_7, %accumulated_value_8 = vector.scan <add>, %5, %6 {inclusive = false, reduction_dim = 0 : i64} : vector<3x2xf32>, vector<2xf32>
    %dest_9, %accumulated_value_10 = vector.scan <add>, %5, %7 {inclusive = false, reduction_dim = 1 : i64} : vector<3x2xf32>, vector<3xf32>
    vector.print %dest : vector<3x2xf32>
    vector.print %accumulated_value : vector<2xf32>
    vector.print %dest_5 : vector<3x2xf32>
    vector.print %accumulated_value_6 : vector<3xf32>
    vector.print %dest_7 : vector<3x2xf32>
    vector.print %accumulated_value_8 : vector<2xf32>
    vector.print %dest_9 : vector<3x2xf32>
    vector.print %accumulated_value_10 : vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
    %3 = "arith.constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %4 = "arith.constant"() <{value = 5.000000e+00 : f32}> : () -> f32
    %5 = "arith.constant"() <{value = 6.000000e+00 : f32}> : () -> f32
    %6 = "vector.broadcast"(%0) : (f32) -> vector<3x2xf32>
    %7 = "vector.insert"(%1, %6) <{static_position = array<i64: 0, 1>}> : (f32, vector<3x2xf32>) -> vector<3x2xf32>
    %8 = "vector.insert"(%2, %7) <{static_position = array<i64: 1, 0>}> : (f32, vector<3x2xf32>) -> vector<3x2xf32>
    %9 = "vector.insert"(%3, %8) <{static_position = array<i64: 1, 1>}> : (f32, vector<3x2xf32>) -> vector<3x2xf32>
    %10 = "vector.insert"(%4, %9) <{static_position = array<i64: 2, 0>}> : (f32, vector<3x2xf32>) -> vector<3x2xf32>
    %11 = "vector.insert"(%5, %10) <{static_position = array<i64: 2, 1>}> : (f32, vector<3x2xf32>) -> vector<3x2xf32>
    "vector.print"(%11) <{punctuation = #vector.punctuation<newline>}> : (vector<3x2xf32>) -> ()
    %12 = "vector.broadcast"(%5) : (f32) -> vector<2xf32>
    %13 = "vector.broadcast"(%5) : (f32) -> vector<3xf32>
    %14:2 = "vector.scan"(%11, %12) <{inclusive = true, kind = #vector.kind<add>, reduction_dim = 0 : i64}> : (vector<3x2xf32>, vector<2xf32>) -> (vector<3x2xf32>, vector<2xf32>)
    %15:2 = "vector.scan"(%11, %13) <{inclusive = true, kind = #vector.kind<add>, reduction_dim = 1 : i64}> : (vector<3x2xf32>, vector<3xf32>) -> (vector<3x2xf32>, vector<3xf32>)
    %16:2 = "vector.scan"(%11, %12) <{inclusive = false, kind = #vector.kind<add>, reduction_dim = 0 : i64}> : (vector<3x2xf32>, vector<2xf32>) -> (vector<3x2xf32>, vector<2xf32>)
    %17:2 = "vector.scan"(%11, %13) <{inclusive = false, kind = #vector.kind<add>, reduction_dim = 1 : i64}> : (vector<3x2xf32>, vector<3xf32>) -> (vector<3x2xf32>, vector<3xf32>)
    "vector.print"(%14#0) <{punctuation = #vector.punctuation<newline>}> : (vector<3x2xf32>) -> ()
    "vector.print"(%14#1) <{punctuation = #vector.punctuation<newline>}> : (vector<2xf32>) -> ()
    "vector.print"(%15#0) <{punctuation = #vector.punctuation<newline>}> : (vector<3x2xf32>) -> ()
    "vector.print"(%15#1) <{punctuation = #vector.punctuation<newline>}> : (vector<3xf32>) -> ()
    "vector.print"(%16#0) <{punctuation = #vector.punctuation<newline>}> : (vector<3x2xf32>) -> ()
    "vector.print"(%16#1) <{punctuation = #vector.punctuation<newline>}> : (vector<2xf32>) -> ()
    "vector.print"(%17#0) <{punctuation = #vector.punctuation<newline>}> : (vector<3x2xf32>) -> ()
    "vector.print"(%17#1) <{punctuation = #vector.punctuation<newline>}> : (vector<3xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vector_dialect_cover_10 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [Shader], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @kernel_vector_deinterleave(%arg0 : memref<4xi32>, %arg1 : memref<2xi32>, %arg2 : memref<2xi32>)
      kernel attributes { spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [1, 1, 1]>} {

      %idx0 = arith.constant 0 : index
      %idx1 = arith.constant 1 : index
      %idx2 = arith.constant 2 : index
      %idx3 = arith.constant 3 : index

      %src = arith.constant dense<[0, 0, 0, 0]> : vector<4xi32>

      %val0 = memref.load %arg0[%idx0] : memref<4xi32>
      %val1 = memref.load %arg0[%idx1] : memref<4xi32>
      %val2 = memref.load %arg0[%idx2] : memref<4xi32>
      %val3 = memref.load %arg0[%idx3] : memref<4xi32>

      %src0 = vector.insert %val0, %src[0] : i32 into vector<4xi32>
      %src1 = vector.insert %val1, %src0[1] : i32 into vector<4xi32>
      %src2 = vector.insert %val2, %src1[2] : i32 into vector<4xi32>
      %src3 = vector.insert %val3, %src2[3] : i32 into vector<4xi32>

      %res0, %res1 = vector.deinterleave %src3 : vector<4xi32> -> vector<2xi32>

      %res0_0 = vector.extract %res0[0] : i32 from vector<2xi32>
      %res0_1 = vector.extract %res0[1] : i32 from vector<2xi32>
      %res1_0 = vector.extract %res1[0] : i32 from vector<2xi32>
      %res1_1 = vector.extract %res1[1] : i32 from vector<2xi32>

      memref.store %res0_0, %arg1[%idx0]: memref<2xi32>
      memref.store %res0_1, %arg1[%idx1]: memref<2xi32>
      memref.store %res1_0, %arg2[%idx0]: memref<2xi32>
      memref.store %res1_1, %arg2[%idx1]: memref<2xi32>

      gpu.return
    }
  }

  func.func @main() {
    %idx0 = arith.constant 0 : index
    %idx1 = arith.constant 1 : index
    %idx4 = arith.constant 4 : index

    // Allocate 3 buffers.
    %buf0 = memref.alloc() : memref<4xi32>
    %buf1 = memref.alloc() : memref<2xi32>
    %buf2 = memref.alloc() : memref<2xi32>

    // Initialize input buffer.
    %buf0_vals = arith.constant dense<[0, 1, 2, 3]> : vector<4xi32>
    vector.store %buf0_vals, %buf0[%idx0] : memref<4xi32>, vector<4xi32>

    // Initialize output buffers.
    %value0 = arith.constant 0 : i32
    %buf3 = memref.cast %buf1 : memref<2xi32> to memref<?xi32>
    %buf4 = memref.cast %buf2 : memref<2xi32> to memref<?xi32>
    call @fillResource1DInt(%buf3, %value0) : (memref<?xi32>, i32) -> ()
    call @fillResource1DInt(%buf4, %value0) : (memref<?xi32>, i32) -> ()

    gpu.launch_func @kernels::@kernel_vector_deinterleave
        blocks in (%idx4, %idx1, %idx1) threads in (%idx1, %idx1, %idx1)
        args(%buf0 : memref<4xi32>, %buf1 : memref<2xi32>, %buf2 : memref<2xi32>)
    %buf5 = memref.cast %buf3 : memref<?xi32> to memref<*xi32>
    %buf6 = memref.cast %buf4 : memref<?xi32> to memref<*xi32>
    call @printMemrefI32(%buf5) : (memref<*xi32>) -> ()
    call @printMemrefI32(%buf6) : (memref<*xi32>) -> ()
    return
  }
  func.func private @fillResource1DInt(%0 : memref<?xi32>, %1 : i32)
  func.func private @printMemrefI32(%ptr : memref<*xi32>)
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @kernel_vector_deinterleave(%arg0: memref<4xi32>, %arg1: memref<2xi32>, %arg2: memref<2xi32>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [1, 1, 1]>} {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c2 = arith.constant 2 : index
      %c3 = arith.constant 3 : index
      %cst = arith.constant dense<0> : vector<4xi32>
      %0 = memref.load %arg0[%c0] : memref<4xi32>
      %1 = memref.load %arg0[%c1] : memref<4xi32>
      %2 = memref.load %arg0[%c2] : memref<4xi32>
      %3 = memref.load %arg0[%c3] : memref<4xi32>
      %4 = vector.insert %0, %cst [0] : i32 into vector<4xi32>
      %5 = vector.insert %1, %4 [1] : i32 into vector<4xi32>
      %6 = vector.insert %2, %5 [2] : i32 into vector<4xi32>
      %7 = vector.insert %3, %6 [3] : i32 into vector<4xi32>
      %res1, %res2 = vector.deinterleave %7 : vector<4xi32> -> vector<2xi32>
      %8 = vector.extract %res1[0] : i32 from vector<2xi32>
      %9 = vector.extract %res1[1] : i32 from vector<2xi32>
      %10 = vector.extract %res2[0] : i32 from vector<2xi32>
      %11 = vector.extract %res2[1] : i32 from vector<2xi32>
      memref.store %8, %arg1[%c0] : memref<2xi32>
      memref.store %9, %arg1[%c1] : memref<2xi32>
      memref.store %10, %arg2[%c0] : memref<2xi32>
      memref.store %11, %arg2[%c1] : memref<2xi32>
      gpu.return
    }
  }
  func.func @main() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %alloc = memref.alloc() : memref<4xi32>
    %alloc_0 = memref.alloc() : memref<2xi32>
    %alloc_1 = memref.alloc() : memref<2xi32>
    %cst = arith.constant dense<[0, 1, 2, 3]> : vector<4xi32>
    vector.store %cst, %alloc[%c0] : memref<4xi32>, vector<4xi32>
    %c0_i32 = arith.constant 0 : i32
    %cast = memref.cast %alloc_0 : memref<2xi32> to memref<?xi32>
    %cast_2 = memref.cast %alloc_1 : memref<2xi32> to memref<?xi32>
    call @fillResource1DInt(%cast, %c0_i32) : (memref<?xi32>, i32) -> ()
    call @fillResource1DInt(%cast_2, %c0_i32) : (memref<?xi32>, i32) -> ()
    gpu.launch_func  @kernels::@kernel_vector_deinterleave blocks in (%c4, %c1, %c1) threads in (%c1, %c1, %c1)  args(%alloc : memref<4xi32>, %alloc_0 : memref<2xi32>, %alloc_1 : memref<2xi32>)
    %cast_3 = memref.cast %cast : memref<?xi32> to memref<*xi32>
    %cast_4 = memref.cast %cast_2 : memref<?xi32> to memref<*xi32>
    call @printMemrefI32(%cast_3) : (memref<*xi32>) -> ()
    call @printMemrefI32(%cast_4) : (memref<*xi32>) -> ()
    return
  }
  func.func private @fillResource1DInt(memref<?xi32>, i32)
  func.func private @printMemrefI32(memref<*xi32>)
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (memref<4xi32>, memref<2xi32>, memref<2xi32>) -> (), kernel}> ({
    ^bb0(%arg0: memref<4xi32>, %arg1: memref<2xi32>, %arg2: memref<2xi32>):
      %12 = "arith.constant"() <{value = 0 : index}> : () -> index
      %13 = "arith.constant"() <{value = 1 : index}> : () -> index
      %14 = "arith.constant"() <{value = 2 : index}> : () -> index
      %15 = "arith.constant"() <{value = 3 : index}> : () -> index
      %16 = "arith.constant"() <{value = dense<0> : vector<4xi32>}> : () -> vector<4xi32>
      %17 = "memref.load"(%arg0, %12) : (memref<4xi32>, index) -> i32
      %18 = "memref.load"(%arg0, %13) : (memref<4xi32>, index) -> i32
      %19 = "memref.load"(%arg0, %14) : (memref<4xi32>, index) -> i32
      %20 = "memref.load"(%arg0, %15) : (memref<4xi32>, index) -> i32
      %21 = "vector.insert"(%17, %16) <{static_position = array<i64: 0>}> : (i32, vector<4xi32>) -> vector<4xi32>
      %22 = "vector.insert"(%18, %21) <{static_position = array<i64: 1>}> : (i32, vector<4xi32>) -> vector<4xi32>
      %23 = "vector.insert"(%19, %22) <{static_position = array<i64: 2>}> : (i32, vector<4xi32>) -> vector<4xi32>
      %24 = "vector.insert"(%20, %23) <{static_position = array<i64: 3>}> : (i32, vector<4xi32>) -> vector<4xi32>
      %25:2 = "vector.deinterleave"(%24) : (vector<4xi32>) -> (vector<2xi32>, vector<2xi32>)
      %26 = "vector.extract"(%25#0) <{static_position = array<i64: 0>}> : (vector<2xi32>) -> i32
      %27 = "vector.extract"(%25#0) <{static_position = array<i64: 1>}> : (vector<2xi32>) -> i32
      %28 = "vector.extract"(%25#1) <{static_position = array<i64: 0>}> : (vector<2xi32>) -> i32
      %29 = "vector.extract"(%25#1) <{static_position = array<i64: 1>}> : (vector<2xi32>) -> i32
      "memref.store"(%26, %arg1, %12) : (i32, memref<2xi32>, index) -> ()
      "memref.store"(%27, %arg1, %13) : (i32, memref<2xi32>, index) -> ()
      "memref.store"(%28, %arg2, %12) : (i32, memref<2xi32>, index) -> ()
      "memref.store"(%29, %arg2, %13) : (i32, memref<2xi32>, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [1, 1, 1]>, sym_name = "kernel_vector_deinterleave"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xi32>
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    %6 = "arith.constant"() <{value = dense<[0, 1, 2, 3]> : vector<4xi32>}> : () -> vector<4xi32>
    "vector.store"(%6, %3, %0) : (vector<4xi32>, memref<4xi32>, index) -> ()
    %7 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %8 = "memref.cast"(%4) : (memref<2xi32>) -> memref<?xi32>
    %9 = "memref.cast"(%5) : (memref<2xi32>) -> memref<?xi32>
    "func.call"(%8, %7) <{callee = @fillResource1DInt}> : (memref<?xi32>, i32) -> ()
    "func.call"(%9, %7) <{callee = @fillResource1DInt}> : (memref<?xi32>, i32) -> ()
    "gpu.launch_func"(%2, %1, %1, %1, %1, %1, %3, %4, %5) <{kernel = @kernels::@kernel_vector_deinterleave, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 3, 0>}> : (index, index, index, index, index, index, memref<4xi32>, memref<2xi32>, memref<2xi32>) -> ()
    %10 = "memref.cast"(%8) : (memref<?xi32>) -> memref<*xi32>
    %11 = "memref.cast"(%9) : (memref<?xi32>) -> memref<*xi32>
    "func.call"(%10) <{callee = @printMemrefI32}> : (memref<*xi32>) -> ()
    "func.call"(%11) <{callee = @printMemrefI32}> : (memref<*xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi32>, i32) -> (), sym_name = "fillResource1DInt", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xi32>) -> (), sym_name = "printMemrefI32", sym_visibility = "private"}> ({
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept vector_dialect_cover_11 {
            input: r#"module attributes {
  gpu.container_module,
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [Shader], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>
} {
  gpu.module @kernels {
    gpu.func @kernel_vector_interleave(%arg0 : memref<2xi32>, %arg1 : memref<2xi32>, %arg2 : memref<4xi32>)
      kernel attributes { spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [1, 1, 1]>} {
      %idx0 = arith.constant 0 : index
      %idx1 = arith.constant 1 : index
      %idx2 = arith.constant 2 : index
      %idx3 = arith.constant 3 : index
      %idx4 = arith.constant 4 : index

      %lhs = arith.constant dense<[0, 0]> : vector<2xi32>
      %rhs = arith.constant dense<[0, 0]> : vector<2xi32>

      %val0 = memref.load %arg0[%idx0] : memref<2xi32>
      %val1 = memref.load %arg0[%idx1] : memref<2xi32>
      %val2 = memref.load %arg1[%idx0] : memref<2xi32>
      %val3 = memref.load %arg1[%idx1] : memref<2xi32>

      %lhs0 = vector.insert %val0, %lhs[%idx0] : i32 into vector<2xi32>
      %lhs1 = vector.insert %val1, %lhs0[%idx1] : i32 into vector<2xi32>
      %rhs0 = vector.insert %val2, %rhs[%idx0] : i32 into vector<2xi32>
      %rhs1 = vector.insert %val3, %rhs0[%idx1] : i32 into vector<2xi32>

      %interleave = vector.interleave %lhs1, %rhs1 : vector<2xi32> -> vector<4xi32>

      %res0 = vector.extract %interleave[%idx0] : i32 from vector<4xi32>
      %res1 = vector.extract %interleave[%idx1] : i32 from vector<4xi32>
      %res2 = vector.extract %interleave[%idx2] : i32 from vector<4xi32>
      %res3 = vector.extract %interleave[%idx3] : i32 from vector<4xi32>

      memref.store %res0, %arg2[%idx0]: memref<4xi32>
      memref.store %res1, %arg2[%idx1]: memref<4xi32>
      memref.store %res2, %arg2[%idx2]: memref<4xi32>
      memref.store %res3, %arg2[%idx3]: memref<4xi32>

      gpu.return
    }
  }

  func.func @main() {
    // Allocate 3 buffers.
    %buf0 = memref.alloc() : memref<2xi32>
    %buf1 = memref.alloc() : memref<2xi32>
    %buf2 = memref.alloc() : memref<4xi32>

    %idx0 = arith.constant 0 : index
    %idx1 = arith.constant 1 : index
    %idx4 = arith.constant 4 : index

    // Initialize input buffer.
    %buf0_vals = arith.constant dense<[0, 1]> : vector<2xi32>
    %buf1_vals = arith.constant dense<[2, 3]> : vector<2xi32>
    vector.store %buf0_vals, %buf0[%idx0] : memref<2xi32>, vector<2xi32>
    vector.store %buf1_vals, %buf1[%idx0] : memref<2xi32>, vector<2xi32>

    // Initialize output buffer.
    %value0 = arith.constant 0 : i32
    %buf3 = memref.cast %buf2 : memref<4xi32> to memref<?xi32>
    call @fillResource1DInt(%buf3, %value0) : (memref<?xi32>, i32) -> ()

    gpu.launch_func @kernels::@kernel_vector_interleave
        blocks in (%idx4, %idx1, %idx1) threads in (%idx1, %idx1, %idx1)
        args(%buf0 : memref<2xi32>, %buf1 : memref<2xi32>, %buf2 : memref<4xi32>)
    %buf4 = memref.cast %buf3 : memref<?xi32> to memref<*xi32>
    call @printMemrefI32(%buf4) : (memref<*xi32>) -> ()
    return
  }
  func.func private @fillResource1DInt(%0 : memref<?xi32>, %1 : i32)
  func.func private @printMemrefI32(%ptr : memref<*xi32>)
}
"#,
            custom: r#"module attributes {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} {
  gpu.module @kernels {
    gpu.func @kernel_vector_interleave(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: memref<4xi32>) kernel attributes {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [1, 1, 1]>} {
      %c0 = arith.constant 0 : index
      %c1 = arith.constant 1 : index
      %c2 = arith.constant 2 : index
      %c3 = arith.constant 3 : index
      %c4 = arith.constant 4 : index
      %cst = arith.constant dense<0> : vector<2xi32>
      %cst_0 = arith.constant dense<0> : vector<2xi32>
      %0 = memref.load %arg0[%c0] : memref<2xi32>
      %1 = memref.load %arg0[%c1] : memref<2xi32>
      %2 = memref.load %arg1[%c0] : memref<2xi32>
      %3 = memref.load %arg1[%c1] : memref<2xi32>
      %4 = vector.insert %0, %cst [%c0] : i32 into vector<2xi32>
      %5 = vector.insert %1, %4 [%c1] : i32 into vector<2xi32>
      %6 = vector.insert %2, %cst_0 [%c0] : i32 into vector<2xi32>
      %7 = vector.insert %3, %6 [%c1] : i32 into vector<2xi32>
      %8 = vector.interleave %5, %7 : vector<2xi32> -> vector<4xi32>
      %9 = vector.extract %8[%c0] : i32 from vector<4xi32>
      %10 = vector.extract %8[%c1] : i32 from vector<4xi32>
      %11 = vector.extract %8[%c2] : i32 from vector<4xi32>
      %12 = vector.extract %8[%c3] : i32 from vector<4xi32>
      memref.store %9, %arg2[%c0] : memref<4xi32>
      memref.store %10, %arg2[%c1] : memref<4xi32>
      memref.store %11, %arg2[%c2] : memref<4xi32>
      memref.store %12, %arg2[%c3] : memref<4xi32>
      gpu.return
    }
  }
  func.func @main() {
    %alloc = memref.alloc() : memref<2xi32>
    %alloc_0 = memref.alloc() : memref<2xi32>
    %alloc_1 = memref.alloc() : memref<4xi32>
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %cst = arith.constant dense<[0, 1]> : vector<2xi32>
    %cst_2 = arith.constant dense<[2, 3]> : vector<2xi32>
    vector.store %cst, %alloc[%c0] : memref<2xi32>, vector<2xi32>
    vector.store %cst_2, %alloc_0[%c0] : memref<2xi32>, vector<2xi32>
    %c0_i32 = arith.constant 0 : i32
    %cast = memref.cast %alloc_1 : memref<4xi32> to memref<?xi32>
    call @fillResource1DInt(%cast, %c0_i32) : (memref<?xi32>, i32) -> ()
    gpu.launch_func  @kernels::@kernel_vector_interleave blocks in (%c4, %c1, %c1) threads in (%c1, %c1, %c1)  args(%alloc : memref<2xi32>, %alloc_0 : memref<2xi32>, %alloc_1 : memref<4xi32>)
    %cast_3 = memref.cast %cast : memref<?xi32> to memref<*xi32>
    call @printMemrefI32(%cast_3) : (memref<*xi32>) -> ()
    return
  }
  func.func private @fillResource1DInt(memref<?xi32>, i32)
  func.func private @printMemrefI32(memref<*xi32>)
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = (memref<2xi32>, memref<2xi32>, memref<4xi32>) -> (), kernel}> ({
    ^bb0(%arg0: memref<2xi32>, %arg1: memref<2xi32>, %arg2: memref<4xi32>):
      %11 = "arith.constant"() <{value = 0 : index}> : () -> index
      %12 = "arith.constant"() <{value = 1 : index}> : () -> index
      %13 = "arith.constant"() <{value = 2 : index}> : () -> index
      %14 = "arith.constant"() <{value = 3 : index}> : () -> index
      %15 = "arith.constant"() <{value = 4 : index}> : () -> index
      %16 = "arith.constant"() <{value = dense<0> : vector<2xi32>}> : () -> vector<2xi32>
      %17 = "arith.constant"() <{value = dense<0> : vector<2xi32>}> : () -> vector<2xi32>
      %18 = "memref.load"(%arg0, %11) : (memref<2xi32>, index) -> i32
      %19 = "memref.load"(%arg0, %12) : (memref<2xi32>, index) -> i32
      %20 = "memref.load"(%arg1, %11) : (memref<2xi32>, index) -> i32
      %21 = "memref.load"(%arg1, %12) : (memref<2xi32>, index) -> i32
      %22 = "vector.insert"(%18, %16, %11) <{static_position = array<i64: -9223372036854775808>}> : (i32, vector<2xi32>, index) -> vector<2xi32>
      %23 = "vector.insert"(%19, %22, %12) <{static_position = array<i64: -9223372036854775808>}> : (i32, vector<2xi32>, index) -> vector<2xi32>
      %24 = "vector.insert"(%20, %17, %11) <{static_position = array<i64: -9223372036854775808>}> : (i32, vector<2xi32>, index) -> vector<2xi32>
      %25 = "vector.insert"(%21, %24, %12) <{static_position = array<i64: -9223372036854775808>}> : (i32, vector<2xi32>, index) -> vector<2xi32>
      %26 = "vector.interleave"(%23, %25) : (vector<2xi32>, vector<2xi32>) -> vector<4xi32>
      %27 = "vector.extract"(%26, %11) <{static_position = array<i64: -9223372036854775808>}> : (vector<4xi32>, index) -> i32
      %28 = "vector.extract"(%26, %12) <{static_position = array<i64: -9223372036854775808>}> : (vector<4xi32>, index) -> i32
      %29 = "vector.extract"(%26, %13) <{static_position = array<i64: -9223372036854775808>}> : (vector<4xi32>, index) -> i32
      %30 = "vector.extract"(%26, %14) <{static_position = array<i64: -9223372036854775808>}> : (vector<4xi32>, index) -> i32
      "memref.store"(%27, %arg2, %11) : (i32, memref<4xi32>, index) -> ()
      "memref.store"(%28, %arg2, %12) : (i32, memref<4xi32>, index) -> ()
      "memref.store"(%29, %arg2, %13) : (i32, memref<4xi32>, index) -> ()
      "memref.store"(%30, %arg2, %14) : (i32, memref<4xi32>, index) -> ()
      "gpu.return"() : () -> ()
    }) {spirv.entry_point_abi = #spirv.entry_point_abi<workgroup_size = [1, 1, 1]>, sym_name = "kernel_vector_interleave"} : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xi32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xi32>
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 1 : index}> : () -> index
    %5 = "arith.constant"() <{value = 4 : index}> : () -> index
    %6 = "arith.constant"() <{value = dense<[0, 1]> : vector<2xi32>}> : () -> vector<2xi32>
    %7 = "arith.constant"() <{value = dense<[2, 3]> : vector<2xi32>}> : () -> vector<2xi32>
    "vector.store"(%6, %0, %3) : (vector<2xi32>, memref<2xi32>, index) -> ()
    "vector.store"(%7, %1, %3) : (vector<2xi32>, memref<2xi32>, index) -> ()
    %8 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %9 = "memref.cast"(%2) : (memref<4xi32>) -> memref<?xi32>
    "func.call"(%9, %8) <{callee = @fillResource1DInt}> : (memref<?xi32>, i32) -> ()
    "gpu.launch_func"(%5, %4, %4, %4, %4, %4, %0, %1, %2) <{kernel = @kernels::@kernel_vector_interleave, operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 3, 0>}> : (index, index, index, index, index, index, memref<2xi32>, memref<2xi32>, memref<4xi32>) -> ()
    %10 = "memref.cast"(%9) : (memref<?xi32>) -> memref<*xi32>
    "func.call"(%10) <{callee = @printMemrefI32}> : (memref<*xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<?xi32>, i32) -> (), sym_name = "fillResource1DInt", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xi32>) -> (), sym_name = "printMemrefI32", sym_visibility = "private"}> ({
  }) : () -> ()
}) {gpu.container_module, spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], [SPV_KHR_storage_buffer_storage_class]>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept vector_dialect_cover_12 {
            input: r#"// Captured variable names for `vector.shuffle` operations follow the L#SH# convention,
// where L# refers to the level of the tree the shuffle belongs to, and SH# refers to
// the shuffle index within that level.

func.func @unsupported_trivial_forwarding(%a: vector<8xf32>) -> vector<8xf32> {
  %0:8 = vector.to_elements %a : vector<8xf32>
  %1 = vector.from_elements %0#0, %0#1, %0#2, %0#3, %0#4, %0#5, %0#6, %0#7 : vector<8xf32>
  return %1 : vector<8xf32>
}

// No shuffle tree needed for trivial forwarding case.
"#,
            custom: r#"module {
  func.func @unsupported_trivial_forwarding(%arg0: vector<8xf32>) -> vector<8xf32> {
    %0:8 = vector.to_elements %arg0 : vector<8xf32>
    %1 = vector.from_elements %0#0, %0#1, %0#2, %0#3, %0#4, %0#5, %0#6, %0#7 : vector<8xf32>
    return %1 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>) -> vector<8xf32>, sym_name = "unsupported_trivial_forwarding"}> ({
  ^bb0(%arg0: vector<8xf32>):
    %0:8 = "vector.to_elements"(%arg0) : (vector<8xf32>) -> (f32, f32, f32, f32, f32, f32, f32, f32)
    %1 = "vector.from_elements"(%0#0, %0#1, %0#2, %0#3, %0#4, %0#5, %0#6, %0#7) : (f32, f32, f32, f32, f32, f32, f32, f32) -> vector<8xf32>
    "func.return"(%1) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify vector_rule_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>, tensor<3xf32>) -> tensor<3xf32>, sym_name = "vector_gather"}> ({
  ^bb0(%arg0: tensor<64xf32>, %arg1: tensor<3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 3 : index}> : () -> index
    %3 = "vector.create_mask"(%2) : (index) -> vector<4xi1>
    %4 = "vector.mask"(%3) ({
      %14 = "vector.transfer_read"(%arg1, %0, %1) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (tensor<3xf32>, index, f32) -> vector<4xf32>
    }) : (vector<4xi1>) -> vector<4xf32>
    %5 = "arith.constant"() <{value = dense<[0, 1, 2, 3]> : vector<4xindex>}> : () -> vector<4xindex>
    %6 = "arith.constant"() <{value = dense<true> : vector<4xi1>}> : () -> vector<4xi1>
    %7 = "arith.constant"() <{value = dense<0.000000e+00> : vector<4xf32>}> : () -> vector<4xf32>
    %8 = "arith.constant"() <{value = 0 : index}> : () -> index
    %9 = "vector.mask"(%3) ({
      %13 = "vector.gather"(%arg0, %8, %5, %6, %7) : (tensor<64xf32>, index, vector<4xindex>, vector<4xi1>, vector<4xf32>) -> vector<4xf32>
      "vector.yield"(%13) : (vector<4xf32>) -> ()
    }) : (vector<4xi1>) -> vector<4xf32>
    %10 = "arith.constant"() <{value = 0 : index}> : () -> index
    %11 = "vector.mask"(%3) ({
      %12 = "vector.transfer_write"(%9, %arg1, %10) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map}> : (vector<4xf32>, tensor<3xf32>, index) -> tensor<3xf32>
      "vector.yield"(%12) : (tensor<3xf32>) -> ()
    }) : (vector<4xi1>) -> tensor<3xf32>
    "func.return"(%11) : (tensor<3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'vector.mask' op expects a terminator within the mask region"#,
        }
    }
}
