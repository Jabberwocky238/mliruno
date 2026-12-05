//! The `bufferization` dialect, as upstream's `BufferizationOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Type;
use crate::ValueId;
use crate::print::Printer;
use crate::Sep;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;

mod alloc_tensor;
pub use alloc_tensor::*;
mod clone;
pub use clone::*;
mod dealloc;
pub use dealloc::*;
mod dealloc_tensor;
pub use dealloc_tensor::*;
mod materialize_in_destination;
pub use materialize_in_destination::*;
mod to_buffer;
pub use to_buffer::*;
mod to_tensor;
pub use to_tensor::*;

/// The `bufferization` dialect.
#[mlir::dialect(
    "bufferization",
    ops = [
        AllocTensorOp<'a>,
        CloneOp<'a>,
        DeallocOp<'a>,
        DeallocTensorOp<'a>,
        crate::dialects::bufferization::MaterializeInDestination<'a>,
        ToBufferOp<'a>,
        ToTensorOp<'a>
    ],
    interfaces = [
        MemoryEffectOpInterface(
            MaterializeInDestination
        ),
        DestinationStyleOpInterface(
            MaterializeInDestination
        )
    ]
)]
pub enum BufferizationDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bufferization_combined_0 {
            input: r#"func.func @tensor_load_of_buffer_cast(%arg0: tensor<?xf32>) -> tensor<?xf32> {
  %0 = bufferization.to_buffer %arg0 : tensor<?xf32> to memref<?xf32>
  %1 = bufferization.to_tensor %0 : memref<?xf32> to tensor<?xf32>
  return %1 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @tensor_load_of_buffer_cast(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %0 = bufferization.to_buffer %arg0 : tensor<?xf32> to memref<?xf32>
    %1 = bufferization.to_tensor %0 : memref<?xf32> to tensor<?xf32>
    return %1 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "tensor_load_of_buffer_cast"}> ({
  ^bb0(%arg0: tensor<?xf32>):
    %0 = "bufferization.to_buffer"(%arg0) : (tensor<?xf32>) -> memref<?xf32>
    %1 = "bufferization.to_tensor"(%0) : (memref<?xf32>) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bufferization_combined_1 {
            input: r#"func.func @buffer_cast_of_tensor_load(%arg0: memref<?xf32>) -> memref<?xf32> {
  %0 = bufferization.to_tensor %arg0 : memref<?xf32> to tensor<?xf32>
  %1 = bufferization.to_buffer %0 : tensor<?xf32> to memref<?xf32>
  return %1 : memref<?xf32>
}
"#,
            custom: r#"module {
  func.func @buffer_cast_of_tensor_load(%arg0: memref<?xf32>) -> memref<?xf32> {
    %0 = bufferization.to_tensor %arg0 : memref<?xf32> to tensor<?xf32>
    %1 = bufferization.to_buffer %0 : tensor<?xf32> to memref<?xf32>
    return %1 : memref<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> memref<?xf32>, sym_name = "buffer_cast_of_tensor_load"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "bufferization.to_tensor"(%arg0) : (memref<?xf32>) -> tensor<?xf32>
    %1 = "bufferization.to_buffer"(%0) : (tensor<?xf32>) -> memref<?xf32>
    "func.return"(%1) : (memref<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bufferization_combined_2 {
            input: r#"func.func @canonicalize_buffer_cast_of_tensor_load_different_address_space(%arg0: memref<?xf32, 2>)
    -> memref<?xf32, 7> {
  %0 = bufferization.to_tensor %arg0 : memref<?xf32, 2> to tensor<?xf32, 7>
  %1 = bufferization.to_buffer %0 : tensor<?xf32, 7> to memref<?xf32, 7>
  return %1 : memref<?xf32, 7>
}
"#,
            custom: r#"module {
  func.func @canonicalize_buffer_cast_of_tensor_load_different_address_space(%arg0: memref<?xf32, 2>) -> memref<?xf32, 7> {
    %0 = bufferization.to_tensor %arg0 : memref<?xf32, 2> to tensor<?xf32, 7 : i64>
    %1 = bufferization.to_buffer %0 : tensor<?xf32, 7 : i64> to memref<?xf32, 7>
    return %1 : memref<?xf32, 7>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32, 2>) -> memref<?xf32, 7>, sym_name = "canonicalize_buffer_cast_of_tensor_load_different_address_space"}> ({
  ^bb0(%arg0: memref<?xf32, 2>):
    %0 = "bufferization.to_tensor"(%arg0) : (memref<?xf32, 2>) -> tensor<?xf32, 7 : i64>
    %1 = "bufferization.to_buffer"(%0) : (tensor<?xf32, 7 : i64>) -> memref<?xf32, 7>
    "func.return"(%1) : (memref<?xf32, 7>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bufferization_dialect_cover_0 {
            input: r#"shard.grid @grid(shape = 4)

func.func @test_alloc_tensor_op(%t: tensor<?x8xf32>, %sz: index)
{
  %sharding = shard.sharding @grid split_axes = [[], [0]] : !shard.sharding
  %sharded = shard.shard %t to %sharding : tensor<?x8xf32>
  %0 = bufferization.alloc_tensor(%sz) : tensor<?x8xf32>
  %sharded0 = shard.shard %0 to %sharding : tensor<?x8xf32>
  %sharded1 = shard.shard %sharded to %sharding annotate_for_users : tensor<?x8xf32>
  %4 = bufferization.alloc_tensor() copy(%sharded1) {escape = true} : tensor<?x8xf32>
  %sharded4 = shard.shard %4 to %sharding : tensor<?x8xf32>
  return
}

func.func @test_dealloc_tensor_op(%arg0: tensor<4xi32>) {
  %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
  %sharded = shard.shard %arg0 to %sharding : tensor<4xi32>
  %sharded1 = shard.shard %sharded to %sharding annotate_for_users : tensor<4xi32>
  bufferization.dealloc_tensor %sharded1 : tensor<4xi32>
  return
}

func.func @test_materialize_in_destination_op(
    %arg0: tensor<?xf32>, %arg1: tensor<?xf32>, %arg2: tensor<8xf32>) -> tensor<8xf32> {
  %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
  %sharded0 = shard.shard %arg0 to %sharding : tensor<?xf32>
  %sharded1 = shard.shard %arg1 to %sharding : tensor<?xf32>
  %sharded2 = shard.shard %arg2 to %sharding : tensor<8xf32>
  %sharded0_in = shard.shard %sharded0 to %sharding annotate_for_users : tensor<?xf32>
  %sharded1_in = shard.shard %sharded1 to %sharding annotate_for_users : tensor<?xf32>
  %0 = bufferization.materialize_in_destination %sharded0_in in %sharded1_in : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
  %sharded_res0 = shard.shard %0 to %sharding : tensor<?xf32>
  %sharded0_in2 = shard.shard %sharded0 to %sharding annotate_for_users : tensor<?xf32>
  %sharded2_in1 = shard.shard %sharded2 to %sharding annotate_for_users : tensor<8xf32>
  %1 = bufferization.materialize_in_destination %sharded0_in2 in %sharded2_in1 : (tensor<?xf32>, tensor<8xf32>) -> tensor<8xf32>
  %sharded_res1 = shard.shard %1 to %sharding : tensor<8xf32>
  %sharded_res1_in = shard.shard %sharded_res1 to %sharding annotate_for_users : tensor<8xf32>
  return %sharded_res1_in : tensor<8xf32>
}
"#,
            custom: r#"module {
  shard.grid @grid(shape = 4)
  func.func @test_alloc_tensor_op(%arg0: tensor<?x8xf32>, %arg1: index) {
    %sharding = shard.sharding @grid split_axes = [[], [0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<?x8xf32>
    %0 = bufferization.alloc_tensor(%arg1) : tensor<?x8xf32>
    %sharding_annotated_0 = shard.shard %0 to %sharding : tensor<?x8xf32>
    %sharding_annotated_1 = shard.shard %sharding_annotated to %sharding annotate_for_users : tensor<?x8xf32>
    %1 = bufferization.alloc_tensor() copy(%sharding_annotated_1) {escape = true} : tensor<?x8xf32>
    %sharding_annotated_2 = shard.shard %1 to %sharding : tensor<?x8xf32>
    return
  }
  func.func @test_dealloc_tensor_op(%arg0: tensor<4xi32>) {
    %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<4xi32>
    %sharding_annotated_0 = shard.shard %sharding_annotated to %sharding annotate_for_users : tensor<4xi32>
    bufferization.dealloc_tensor %sharding_annotated_0 : tensor<4xi32>
    return
  }
  func.func @test_materialize_in_destination_op(%arg0: tensor<?xf32>, %arg1: tensor<?xf32>, %arg2: tensor<8xf32>) -> tensor<8xf32> {
    %sharding = shard.sharding @grid split_axes = [[0]] : !shard.sharding
    %sharding_annotated = shard.shard %arg0 to %sharding : tensor<?xf32>
    %sharding_annotated_0 = shard.shard %arg1 to %sharding : tensor<?xf32>
    %sharding_annotated_1 = shard.shard %arg2 to %sharding : tensor<8xf32>
    %sharding_annotated_2 = shard.shard %sharding_annotated to %sharding annotate_for_users : tensor<?xf32>
    %sharding_annotated_3 = shard.shard %sharding_annotated_0 to %sharding annotate_for_users : tensor<?xf32>
    %0 = bufferization.materialize_in_destination %sharding_annotated_2 in %sharding_annotated_3 : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %sharding_annotated_4 = shard.shard %0 to %sharding : tensor<?xf32>
    %sharding_annotated_5 = shard.shard %sharding_annotated to %sharding annotate_for_users : tensor<?xf32>
    %sharding_annotated_6 = shard.shard %sharding_annotated_1 to %sharding annotate_for_users : tensor<8xf32>
    %1 = bufferization.materialize_in_destination %sharding_annotated_5 in %sharding_annotated_6 : (tensor<?xf32>, tensor<8xf32>) -> tensor<8xf32>
    %sharding_annotated_7 = shard.shard %1 to %sharding : tensor<8xf32>
    %sharding_annotated_8 = shard.shard %sharding_annotated_7 to %sharding annotate_for_users : tensor<8xf32>
    return %sharding_annotated_8 : tensor<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4>, sym_name = "grid"}> : () -> ()
  "func.func"() <{function_type = (tensor<?x8xf32>, index) -> (), sym_name = "test_alloc_tensor_op"}> ({
  ^bb0(%arg4: tensor<?x8xf32>, %arg5: index):
    %16 = "shard.sharding"() <{grid = @grid, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[], [0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %17 = "shard.shard"(%arg4, %16) : (tensor<?x8xf32>, !shard.sharding) -> tensor<?x8xf32>
    %18 = "bufferization.alloc_tensor"(%arg5) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (index) -> tensor<?x8xf32>
    %19 = "shard.shard"(%18, %16) : (tensor<?x8xf32>, !shard.sharding) -> tensor<?x8xf32>
    %20 = "shard.shard"(%17, %16) <{annotate_for_users}> : (tensor<?x8xf32>, !shard.sharding) -> tensor<?x8xf32>
    %21 = "bufferization.alloc_tensor"(%20) <{operandSegmentSizes = array<i32: 0, 1, 0>}> {escape = true} : (tensor<?x8xf32>) -> tensor<?x8xf32>
    %22 = "shard.shard"(%21, %16) : (tensor<?x8xf32>, !shard.sharding) -> tensor<?x8xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<4xi32>) -> (), sym_name = "test_dealloc_tensor_op"}> ({
  ^bb0(%arg3: tensor<4xi32>):
    %13 = "shard.sharding"() <{grid = @grid, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %14 = "shard.shard"(%arg3, %13) : (tensor<4xi32>, !shard.sharding) -> tensor<4xi32>
    %15 = "shard.shard"(%14, %13) <{annotate_for_users}> : (tensor<4xi32>, !shard.sharding) -> tensor<4xi32>
    "bufferization.dealloc_tensor"(%15) : (tensor<4xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>, tensor<?xf32>, tensor<8xf32>) -> tensor<8xf32>, sym_name = "test_materialize_in_destination_op"}> ({
  ^bb0(%arg0: tensor<?xf32>, %arg1: tensor<?xf32>, %arg2: tensor<8xf32>):
    %0 = "shard.sharding"() <{grid = @grid, operandSegmentSizes = array<i32: 0, 0>, split_axes = #shard<axisarray[[0]]>, static_halo_sizes = array<i64>, static_sharded_dims_offsets = array<i64>}> : () -> !shard.sharding
    %1 = "shard.shard"(%arg0, %0) : (tensor<?xf32>, !shard.sharding) -> tensor<?xf32>
    %2 = "shard.shard"(%arg1, %0) : (tensor<?xf32>, !shard.sharding) -> tensor<?xf32>
    %3 = "shard.shard"(%arg2, %0) : (tensor<8xf32>, !shard.sharding) -> tensor<8xf32>
    %4 = "shard.shard"(%1, %0) <{annotate_for_users}> : (tensor<?xf32>, !shard.sharding) -> tensor<?xf32>
    %5 = "shard.shard"(%2, %0) <{annotate_for_users}> : (tensor<?xf32>, !shard.sharding) -> tensor<?xf32>
    %6 = "bufferization.materialize_in_destination"(%4, %5) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %7 = "shard.shard"(%6, %0) : (tensor<?xf32>, !shard.sharding) -> tensor<?xf32>
    %8 = "shard.shard"(%1, %0) <{annotate_for_users}> : (tensor<?xf32>, !shard.sharding) -> tensor<?xf32>
    %9 = "shard.shard"(%3, %0) <{annotate_for_users}> : (tensor<8xf32>, !shard.sharding) -> tensor<8xf32>
    %10 = "bufferization.materialize_in_destination"(%8, %9) : (tensor<?xf32>, tensor<8xf32>) -> tensor<8xf32>
    %11 = "shard.shard"(%10, %0) : (tensor<8xf32>, !shard.sharding) -> tensor<8xf32>
    %12 = "shard.shard"(%11, %0) <{annotate_for_users}> : (tensor<8xf32>, !shard.sharding) -> tensor<8xf32>
    "func.return"(%12) : (tensor<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bufferization_dialect_cover_1 {
            input: r#"//
// NOTE: this test requires gpu-sm80
//

#CSR = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>

module {
  // Compute matrix vector y = Ax
  func.func @matvec(%A: tensor<1024x64xf64, #CSR>, %x: tensor<64xf64>, %y_in: tensor<1024xf64>) -> tensor<1024xf64> {
    %y_out = linalg.matvec
      ins(%A, %x: tensor<1024x64xf64, #CSR>, tensor<64xf64>)
      outs(%y_in: tensor<1024xf64>) -> tensor<1024xf64>
    return %y_out : tensor<1024xf64>
  }

  memref.global "private" constant @__constant_64xf64 : memref<64xf64> = dense<1.000000e+00> {alignment = 64 : i64}

  func.func @main() {
    %f0 = arith.constant 0.0 : f64
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index

    // Stress test with a dense matrix DA.
    %DA = tensor.generate {
    ^bb0(%i: index, %j: index):
      %k = arith.addi %i, %j : index
      %l = arith.index_cast %k : index to i64
      %f = arith.uitofp %l : i64 to f64
      tensor.yield %f : f64
    } : tensor<1024x64xf64>

    // Convert to a "sparse" 1024 x 64 matrix A.
    %A = sparse_tensor.convert %DA : tensor<1024x64xf64> to tensor<1024x64xf64, #CSR>

    // Initialize dense vector to 1024 zeros.
    %y = tensor.generate {
    ^bb0(%i : index):
      tensor.yield %f0 : f64
    } : tensor<1024xf64>

    // Call the kernel with an vector taken from global memory.
    %xbuf = memref.get_global @__constant_64xf64 : memref<64xf64>
    %x = bufferization.to_tensor %xbuf restrict : memref<64xf64> to tensor<64xf64>
    %0 = call @matvec(%A, %x, %y) : (tensor<1024x64xf64, #CSR>, tensor<64xf64>, tensor<1024xf64>) -> tensor<1024xf64>

    //
    // Sanity check on results.
    //
    //
    %pb0 = vector.transfer_read %0[%c0], %f0 : tensor<1024xf64>, vector<64xf64>
    vector.print %pb0 : vector<64xf64>

    // Release the resources.
    bufferization.dealloc_tensor %A : tensor<1024x64xf64, #CSR>
    return
  }
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @matvec(%arg0: tensor<1024x64xf64, #sparse>, %arg1: tensor<64xf64>, %arg2: tensor<1024xf64>) -> tensor<1024xf64> {
    %0 = linalg.matvec ins(%arg0, %arg1 : tensor<1024x64xf64, #sparse>, tensor<64xf64>) outs(%arg2 : tensor<1024xf64>) -> tensor<1024xf64>
    return %0 : tensor<1024xf64>
  }
  memref.global "private" constant @__constant_64xf64 : memref<64xf64> = dense<1.000000e+00> {alignment = 64 : i64}
  func.func @main() {
    %cst = arith.constant 0.000000e+00 : f64
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %generated = tensor.generate  {
    ^bb0(%arg0: index, %arg1: index):
      %5 = arith.addi %arg0, %arg1 : index
      %6 = arith.index_cast %5 : index to i64
      %7 = arith.uitofp %6 : i64 to f64
      tensor.yield %7 : f64
    } : tensor<1024x64xf64>
    %0 = sparse_tensor.convert %generated : tensor<1024x64xf64> to tensor<1024x64xf64, #sparse>
    %generated_0 = tensor.generate  {
    ^bb0(%arg0: index):
      tensor.yield %cst : f64
    } : tensor<1024xf64>
    %1 = memref.get_global @__constant_64xf64 : memref<64xf64>
    %2 = bufferization.to_tensor %1 restrict : memref<64xf64> to tensor<64xf64>
    %3 = call @matvec(%0, %2, %generated_0) : (tensor<1024x64xf64, #sparse>, tensor<64xf64>, tensor<1024xf64>) -> tensor<1024xf64>
    %4 = vector.transfer_read %3[%c0], %cst : tensor<1024xf64>, vector<64xf64>
    vector.print %4 : vector<64xf64>
    bufferization.dealloc_tensor %0 : tensor<1024x64xf64, #sparse>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0, d1) -> (d1)>
#map2 = affine_map<(d0, d1) -> (d0)>
#map3 = affine_map<(d0) -> (d0)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1024x64xf64, #sparse>, tensor<64xf64>, tensor<1024xf64>) -> tensor<1024xf64>, sym_name = "matvec"}> ({
  ^bb0(%arg3: tensor<1024x64xf64, #sparse>, %arg4: tensor<64xf64>, %arg5: tensor<1024xf64>):
    %13 = "linalg.matvec"(%arg3, %arg4, %arg5) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg6: f64, %arg7: f64, %arg8: f64):
      %14 = "arith.mulf"(%arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %15 = "arith.addf"(%arg8, %14) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%15) : (f64) -> ()
    }) {linalg.memoized_indexing_maps = [#map, #map1, #map2]} : (tensor<1024x64xf64, #sparse>, tensor<64xf64>, tensor<1024xf64>) -> tensor<1024xf64>
    "func.return"(%13) : (tensor<1024xf64>) -> ()
  }) : () -> ()
  "memref.global"() <{alignment = 64 : i64, constant, initial_value = dense<1.000000e+00> : tensor<64xf64>, sym_name = "__constant_64xf64", sym_visibility = "private", type = memref<64xf64>}> : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f64}> : () -> f64
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    %3 = "tensor.generate"() ({
    ^bb0(%arg1: index, %arg2: index):
      %10 = "arith.addi"(%arg1, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %11 = "arith.index_cast"(%10) : (index) -> i64
      %12 = "arith.uitofp"(%11) : (i64) -> f64
      "tensor.yield"(%12) : (f64) -> ()
    }) : () -> tensor<1024x64xf64>
    %4 = "sparse_tensor.convert"(%3) : (tensor<1024x64xf64>) -> tensor<1024x64xf64, #sparse>
    %5 = "tensor.generate"() ({
    ^bb0(%arg0: index):
      "tensor.yield"(%0) : (f64) -> ()
    }) : () -> tensor<1024xf64>
    %6 = "memref.get_global"() <{name = @__constant_64xf64}> : () -> memref<64xf64>
    %7 = "bufferization.to_tensor"(%6) <{restrict}> : (memref<64xf64>) -> tensor<64xf64>
    %8 = "func.call"(%4, %7, %5) <{callee = @matvec}> : (tensor<1024x64xf64, #sparse>, tensor<64xf64>, tensor<1024xf64>) -> tensor<1024xf64>
    %9 = "vector.transfer_read"(%8, %1, %0) <{in_bounds = [false], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map3}> : (tensor<1024xf64>, index, f64) -> vector<64xf64>
    "vector.print"(%9) <{punctuation = #vector.punctuation<newline>}> : (vector<64xf64>) -> ()
    "bufferization.dealloc_tensor"(%4) : (tensor<1024x64xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bufferization_dialect_cover_2 {
            input: r#"func.func @test_inline(%buf : memref<*xf32>) -> (memref<*xf32>, i1) {
  %0:2 = call @inner_func(%buf) : (memref<*xf32>) -> (memref<*xf32>, i1)
  return %0#0, %0#1 : memref<*xf32>, i1
}

func.func @inner_func(%buf : memref<*xf32>) -> (memref<*xf32>, i1) {
  %true = arith.constant true
  %clone = bufferization.clone %buf : memref<*xf32> to memref<*xf32>
  %0 = bufferization.dealloc (%buf : memref<*xf32>) if (%true) retain (%clone : memref<*xf32>)
  return %clone, %0 : memref<*xf32>, i1
}
"#,
            custom: r#"module {
  func.func @test_inline(%arg0: memref<*xf32>) -> (memref<*xf32>, i1) {
    %0:2 = call @inner_func(%arg0) : (memref<*xf32>) -> (memref<*xf32>, i1)
    return %0#0, %0#1 : memref<*xf32>, i1
  }
  func.func @inner_func(%arg0: memref<*xf32>) -> (memref<*xf32>, i1) {
    %true = arith.constant true
    %0 = bufferization.clone %arg0 : memref<*xf32> to memref<*xf32>
    %1 = bufferization.dealloc (%arg0 : memref<*xf32>) if (%true) retain (%0 : memref<*xf32>)
    return %0, %1 : memref<*xf32>, i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> (memref<*xf32>, i1), sym_name = "test_inline"}> ({
  ^bb0(%arg1: memref<*xf32>):
    %3:2 = "func.call"(%arg1) <{callee = @inner_func}> : (memref<*xf32>) -> (memref<*xf32>, i1)
    "func.return"(%3#0, %3#1) : (memref<*xf32>, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xf32>) -> (memref<*xf32>, i1), sym_name = "inner_func"}> ({
  ^bb0(%arg0: memref<*xf32>):
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "bufferization.clone"(%arg0) : (memref<*xf32>) -> memref<*xf32>
    %2 = "bufferization.dealloc"(%arg0, %0, %1) <{operandSegmentSizes = array<i32: 1, 1, 1>}> : (memref<*xf32>, i1, memref<*xf32>) -> i1
    "func.return"(%1, %2) : (memref<*xf32>, i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
