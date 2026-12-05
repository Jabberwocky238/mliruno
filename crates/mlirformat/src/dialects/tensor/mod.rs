//! The `tensor` dialect, as upstream's `TensorOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod bitcast;
pub use bitcast::*;
mod cast;
pub use cast::*;
mod collapse_shape;
pub use collapse_shape::*;
mod concat;
pub use concat::*;
mod dim;
pub use dim::*;
mod empty;
pub use empty::*;
mod expand_shape;
pub use expand_shape::*;
mod extract;
pub use extract::*;
mod extract_slice;
pub use extract_slice::*;
mod from_elements;
pub use from_elements::*;
mod gather;
pub use gather::*;
mod generate;
pub use generate::*;
mod insert;
pub use insert::*;
mod insert_slice;
pub use insert_slice::*;
mod pad;
pub use pad::*;
mod parallel_insert_slice;
pub use parallel_insert_slice::*;
mod rank;
pub use rank::*;
mod reshape;
pub use reshape::*;
mod scatter;
pub use scatter::*;
mod splat;
pub use splat::*;
mod r#yield;
pub use r#yield::*;

/// The `tensor` dialect.
#[mlir::dialect(
    "tensor",
    ops = [
        BitcastOp<'a>,
        CastOp<'a>,
        CollapseShapeOp<'a>,
        ConcatOp<'a>,
        DimOp<'a>,
        EmptyOp<'a>,
        ExpandShapeOp<'a>,
        ExtractOp<'a>,
        ExtractSliceOp<'a>,
        FromElementsOp<'a>,
        GatherOp<'a>,
        GenerateOp<'a>,
        InsertOp<'a>,
        InsertSliceOp<'a>,
        PadOp<'a>,
        ParallelInsertSliceOp<'a>,
        RankOp<'a>,
        ReshapeOp<'a>,
        ScatterOp<'a>,
        SplatOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        ConditionallySpeculatable(
            DimOp
        ),
        CastOpInterface(
            CastOp,
            BitcastOp
        ),
        DestinationStyleOpInterface(
            InsertOp,
            InsertSliceOp
        ),
        OffsetSizeAndStrideOpInterface(
            ExtractSliceOp,
            InsertSliceOp,
            ParallelInsertSliceOp
        )
    ]
)]
pub enum TensorDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tensor_combined_0 {
            input: r#"func.func @extract_from_tensor.generate(%idx: index, %tensor: tensor<*xf32>) -> index {
  %size = tensor.rank %tensor : tensor<*xf32>
  %0 = tensor.generate %size {
    ^bb0(%arg0: index):
    %1 = tensor.dim %tensor, %arg0 : tensor<*xf32>
    tensor.yield %1 : index
  } : tensor<?xindex>
  %1 = tensor.extract %0[%idx] : tensor<?xindex>
  return %1 : index
}
"#,
            custom: r#"module {
  func.func @extract_from_tensor.generate(%arg0: index, %arg1: tensor<*xf32>) -> index {
    %rank = tensor.rank %arg1 : tensor<*xf32>
    %generated = tensor.generate %rank {
    ^bb0(%arg2: index):
      %dim = tensor.dim %arg1, %arg2 : tensor<*xf32>
      tensor.yield %dim : index
    } : tensor<?xindex>
    %extracted = tensor.extract %generated[%arg0] : tensor<?xindex>
    return %extracted : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, tensor<*xf32>) -> index, sym_name = "extract_from_tensor.generate"}> ({
  ^bb0(%arg0: index, %arg1: tensor<*xf32>):
    %0 = "tensor.rank"(%arg1) : (tensor<*xf32>) -> index
    %1 = "tensor.generate"(%0) ({
    ^bb0(%arg2: index):
      %3 = "tensor.dim"(%arg1, %arg2) : (tensor<*xf32>, index) -> index
      "tensor.yield"(%3) : (index) -> ()
    }) : (index) -> tensor<?xindex>
    %2 = "tensor.extract"(%1, %arg0) : (tensor<?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_combined_1 {
            input: r#"func.func @extract_from_tensor.generate_sideeffects(%idx: index, %tensor: tensor<*xf32>, %mem: memref<?xindex>) -> index {
  %size = tensor.rank %tensor : tensor<*xf32>
  %0 = tensor.generate %size {
    ^bb0(%arg0: index):
    %1 = tensor.dim %tensor, %arg0 : tensor<*xf32>
    memref.store %1, %mem[%arg0] : memref<?xindex>
    tensor.yield %1 : index
  } : tensor<?xindex>
  %1 = tensor.extract %0[%idx] : tensor<?xindex>
  return %1 : index
}
"#,
            custom: r#"module {
  func.func @extract_from_tensor.generate_sideeffects(%arg0: index, %arg1: tensor<*xf32>, %arg2: memref<?xindex>) -> index {
    %rank = tensor.rank %arg1 : tensor<*xf32>
    %generated = tensor.generate %rank {
    ^bb0(%arg3: index):
      %dim = tensor.dim %arg1, %arg3 : tensor<*xf32>
      memref.store %dim, %arg2[%arg3] : memref<?xindex>
      tensor.yield %dim : index
    } : tensor<?xindex>
    %extracted = tensor.extract %generated[%arg0] : tensor<?xindex>
    return %extracted : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, tensor<*xf32>, memref<?xindex>) -> index, sym_name = "extract_from_tensor.generate_sideeffects"}> ({
  ^bb0(%arg0: index, %arg1: tensor<*xf32>, %arg2: memref<?xindex>):
    %0 = "tensor.rank"(%arg1) : (tensor<*xf32>) -> index
    %1 = "tensor.generate"(%0) ({
    ^bb0(%arg3: index):
      %3 = "tensor.dim"(%arg1, %arg3) : (tensor<*xf32>, index) -> index
      "memref.store"(%3, %arg2, %arg3) : (index, memref<?xindex>, index) -> ()
      "tensor.yield"(%3) : (index) -> ()
    }) : (index) -> tensor<?xindex>
    %2 = "tensor.extract"(%1, %arg0) : (tensor<?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_combined_2 {
            input: r#"func.func @extract_from_tensor.generate_2d(%idx0: index, %idx1: index, %tensor: tensor<*xf32>) -> index {
  %size = tensor.rank %tensor : tensor<*xf32>
  %0 = tensor.generate %size, %size {
    ^bb0(%arg0: index, %arg1: index):
    %1 = tensor.dim %tensor, %arg0 : tensor<*xf32>
    %2 = tensor.dim %tensor, %arg1 : tensor<*xf32>
    %3 = arith.addi %1, %2 : index
    tensor.yield %3 : index
  } : tensor<?x?xindex>
  %4 = tensor.extract %0[%idx0, %idx1] : tensor<?x?xindex>
  return %4 : index
}
"#,
            custom: r#"module {
  func.func @extract_from_tensor.generate_2d(%arg0: index, %arg1: index, %arg2: tensor<*xf32>) -> index {
    %rank = tensor.rank %arg2 : tensor<*xf32>
    %generated = tensor.generate %rank, %rank {
    ^bb0(%arg3: index, %arg4: index):
      %dim = tensor.dim %arg2, %arg3 : tensor<*xf32>
      %dim_0 = tensor.dim %arg2, %arg4 : tensor<*xf32>
      %0 = arith.addi %dim, %dim_0 : index
      tensor.yield %0 : index
    } : tensor<?x?xindex>
    %extracted = tensor.extract %generated[%arg0, %arg1] : tensor<?x?xindex>
    return %extracted : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, tensor<*xf32>) -> index, sym_name = "extract_from_tensor.generate_2d"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: tensor<*xf32>):
    %0 = "tensor.rank"(%arg2) : (tensor<*xf32>) -> index
    %1 = "tensor.generate"(%0, %0) ({
    ^bb0(%arg3: index, %arg4: index):
      %3 = "tensor.dim"(%arg2, %arg3) : (tensor<*xf32>, index) -> index
      %4 = "tensor.dim"(%arg2, %arg4) : (tensor<*xf32>, index) -> index
      %5 = "arith.addi"(%3, %4) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "tensor.yield"(%5) : (index) -> ()
    }) : (index, index) -> tensor<?x?xindex>
    %2 = "tensor.extract"(%1, %arg0, %arg1) : (tensor<?x?xindex>, index, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_0 {
            input: r#"// This is a regression test. This IR cannot be vectorized, but
// structured.vectorize_children_and_apply_patterns should nevertheless succeed.

#map = affine_map<(d0) -> (d0)>
func.func @not_vectorizable(%arg0: tensor<1x?xf32>, %arg1: index, %arg2: index, %arg3: index) -> tensor<1x128xf32> {
  %c0 = arith.constant 0 : index
  %0 = tensor.empty() : tensor<1x128xf32>
  %1 = scf.for %arg5 = %arg2 to %arg1 step %arg3 iter_args(%arg6 = %0) -> (tensor<1x128xf32>) {
    %extracted_slice = tensor.extract_slice %arg6[0, 0] [1, %arg1] [1, 1] : tensor<1x128xf32> to tensor<?xf32>
    %sz0 = tensor.dim %extracted_slice, %c0 : tensor<?xf32>
    %expanded = tensor.expand_shape %extracted_slice [[0, 1]] output_shape [1, %sz0] : tensor<?xf32> into tensor<1x?xf32>
    %extracted_slice_0 = tensor.extract_slice %arg0[0, %arg3] [1, %arg2] [1, 1] : tensor<1x?xf32> to tensor<?xf32>
    %extracted_slice_1 = tensor.extract_slice %expanded[0, %arg3] [1, %arg2] [1, 1] : tensor<1x?xf32> to tensor<?xf32>
    %2 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%extracted_slice_0 : tensor<?xf32>) outs(%extracted_slice_1 : tensor<?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %3 = arith.addf %in, %out : f32
      linalg.yield %3 : f32
    } -> tensor<?xf32>
    %inserted_slice = tensor.insert_slice %2 into %expanded[0, %arg3] [1, %arg2] [1, 1] : tensor<?xf32> into tensor<1x?xf32>
    %collapsed = tensor.collapse_shape %inserted_slice [[0, 1]] : tensor<1x?xf32> into tensor<?xf32>
    %inserted_slice_2 = tensor.insert_slice %collapsed into %arg6[0, 0] [1, %arg1] [1, 1] : tensor<?xf32> into tensor<1x128xf32>
    scf.yield %inserted_slice_2 : tensor<1x128xf32>
  }
  return %1 : tensor<1x128xf32>
}
module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.vectorize_children_and_apply_patterns %0 : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module {
  func.func @not_vectorizable(%arg0: tensor<1x?xf32>, %arg1: index, %arg2: index, %arg3: index) -> tensor<1x128xf32> {
    %c0 = arith.constant 0 : index
    %0 = tensor.empty() : tensor<1x128xf32>
    %1 = scf.for %arg4 = %arg2 to %arg1 step %arg3 iter_args(%arg5 = %0) -> (tensor<1x128xf32>) {
      %extracted_slice = tensor.extract_slice %arg5[0, 0] [1, %arg1] [1, 1] : tensor<1x128xf32> to tensor<?xf32>
      %dim = tensor.dim %extracted_slice, %c0 : tensor<?xf32>
      %expanded = tensor.expand_shape %extracted_slice [[0, 1]] output_shape [1, %dim] : tensor<?xf32> into tensor<1x?xf32>
      %extracted_slice_0 = tensor.extract_slice %arg0[0, %arg3] [1, %arg2] [1, 1] : tensor<1x?xf32> to tensor<?xf32>
      %extracted_slice_1 = tensor.extract_slice %expanded[0, %arg3] [1, %arg2] [1, 1] : tensor<1x?xf32> to tensor<?xf32>
      %2 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%extracted_slice_0 : tensor<?xf32>) outs(%extracted_slice_1 : tensor<?xf32>) {
      ^bb0(%in: f32, %out: f32):
        %3 = arith.addf %in, %out : f32
        linalg.yield %3 : f32
      } -> tensor<?xf32>
      %inserted_slice = tensor.insert_slice %2 into %expanded[0, %arg3] [1, %arg2] [1, 1] : tensor<?xf32> into tensor<1x?xf32>
      %collapsed = tensor.collapse_shape %inserted_slice [[0, 1]] : tensor<1x?xf32> into tensor<?xf32>
      %inserted_slice_2 = tensor.insert_slice %collapsed into %arg5[0, 0] [1, %arg1] [1, 1] : tensor<?xf32> into tensor<1x128xf32>
      scf.yield %inserted_slice_2 : tensor<1x128xf32>
    }
    return %1 : tensor<1x128xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.vectorize_children_and_apply_patterns %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x?xf32>, index, index, index) -> tensor<1x128xf32>, sym_name = "not_vectorizable"}> ({
  ^bb0(%arg1: tensor<1x?xf32>, %arg2: index, %arg3: index, %arg4: index):
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "tensor.empty"() : () -> tensor<1x128xf32>
    %4 = "scf.for"(%arg3, %arg2, %arg4, %3) ({
    ^bb0(%arg5: index, %arg6: tensor<1x128xf32>):
      %5 = "tensor.extract_slice"(%arg6, %arg2) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 1, -9223372036854775808>, static_strides = array<i64: 1, 1>}> : (tensor<1x128xf32>, index) -> tensor<?xf32>
      %6 = "tensor.dim"(%5, %2) : (tensor<?xf32>, index) -> index
      %7 = "tensor.expand_shape"(%5, %6) <{reassociation = [[0, 1]], static_output_shape = array<i64: 1, -9223372036854775808>}> : (tensor<?xf32>, index) -> tensor<1x?xf32>
      %8 = "tensor.extract_slice"(%arg1, %arg4, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_offsets = array<i64: 0, -9223372036854775808>, static_sizes = array<i64: 1, -9223372036854775808>, static_strides = array<i64: 1, 1>}> : (tensor<1x?xf32>, index, index) -> tensor<?xf32>
      %9 = "tensor.extract_slice"(%7, %arg4, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_offsets = array<i64: 0, -9223372036854775808>, static_sizes = array<i64: 1, -9223372036854775808>, static_strides = array<i64: 1, 1>}> : (tensor<1x?xf32>, index, index) -> tensor<?xf32>
      %10 = "linalg.generic"(%8, %9) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg7: f32, %arg8: f32):
        %14 = "arith.addf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%14) : (f32) -> ()
      }) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
      %11 = "tensor.insert_slice"(%10, %7, %arg4, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 0>, static_offsets = array<i64: 0, -9223372036854775808>, static_sizes = array<i64: 1, -9223372036854775808>, static_strides = array<i64: 1, 1>}> : (tensor<?xf32>, tensor<1x?xf32>, index, index) -> tensor<1x?xf32>
      %12 = "tensor.collapse_shape"(%11) <{reassociation = [[0, 1]]}> : (tensor<1x?xf32>) -> tensor<?xf32>
      %13 = "tensor.insert_slice"(%12, %arg6, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 1, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 1, -9223372036854775808>, static_strides = array<i64: 1, 1>}> : (tensor<?xf32>, tensor<1x128xf32>, index) -> tensor<1x128xf32>
      "scf.yield"(%13) : (tensor<1x128xf32>) -> ()
    }) : (index, index, index, tensor<1x128xf32>) -> tensor<1x128xf32>
    "func.return"(%4) : (tensor<1x128xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.vectorize_children_and_apply_patterns"(%0) : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_1 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
func.func @pad_generic_static(%small_input: tensor<58x1xf32>, %large_input: tensor<64x128xf32>) -> tensor<64x128xf32> {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c16 = arith.constant 16 : index
  %c32 = arith.constant 32 : index
  %zero = arith.constant 0.0 : f32

  %d0 = tensor.dim %large_input, %c0 : tensor<64x128xf32>
  %d1 = tensor.dim %large_input, %c1 : tensor<64x128xf32>

  %pad = tensor.pad %small_input low[4, 60] high[2, 67] {
  ^bb0(%arg0: index, %arg1: index):
    tensor.yield %zero : f32
  } : tensor<58x1xf32> to tensor<64x128xf32>

  %fill = linalg.fill ins(%zero : f32) outs(%large_input : tensor<64x128xf32>) -> tensor<64x128xf32>

  %for0 = scf.for %iv0 = %c0 to %d0 step %c16 iter_args(%arg0 = %fill) -> tensor<64x128xf32> {
    %for1 = scf.for %iv1 = %c0 to %d1 step %c32 iter_args(%arg1 = %arg0) -> tensor<64x128xf32> {
      %0 = tensor.extract_slice %pad[%iv0, %iv1][16, 32][1, 1] : tensor<64x128xf32> to tensor<16x32xf32>
      %1 = tensor.extract_slice %large_input[%iv0, %iv1][16, 32][1, 1] : tensor<64x128xf32> to tensor<16x32xf32>
      %2 = tensor.extract_slice %arg1[%iv0, %iv1][16, 32][1, 1] : tensor<64x128xf32> to tensor<16x32xf32>

      %add = linalg.generic
        {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]}
        ins(%0, %1 : tensor<16x32xf32>, tensor<16x32xf32>) outs(%2 : tensor<16x32xf32>) {
      ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
        %result = arith.addf %arg4, %arg5 : f32
        linalg.yield %result : f32
      } -> tensor<16x32xf32>

      %insert = tensor.insert_slice %add into %arg1[%iv0, %iv1] [16, 32] [1, 1]  : tensor<16x32xf32> into tensor<64x128xf32>
      scf.yield %insert : tensor<64x128xf32>
    }
    scf.yield %for1 : tensor<64x128xf32>
  }
  return %for0 : tensor<64x128xf32>
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @pad_generic_static(%arg0: tensor<58x1xf32>, %arg1: tensor<64x128xf32>) -> tensor<64x128xf32> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c16 = arith.constant 16 : index
    %c32 = arith.constant 32 : index
    %cst = arith.constant 0.000000e+00 : f32
    %dim = tensor.dim %arg1, %c0 : tensor<64x128xf32>
    %dim_0 = tensor.dim %arg1, %c1 : tensor<64x128xf32>
    %padded = tensor.pad %arg0 low[4, 60] high[2, 67] {
    ^bb0(%arg2: index, %arg3: index):
      tensor.yield %cst : f32
    } : tensor<58x1xf32> to tensor<64x128xf32>
    %0 = linalg.fill ins(%cst : f32) outs(%arg1 : tensor<64x128xf32>) -> tensor<64x128xf32>
    %1 = scf.for %arg2 = %c0 to %dim step %c16 iter_args(%arg3 = %0) -> (tensor<64x128xf32>) {
      %2 = scf.for %arg4 = %c0 to %dim_0 step %c32 iter_args(%arg5 = %arg3) -> (tensor<64x128xf32>) {
        %extracted_slice = tensor.extract_slice %padded[%arg2, %arg4] [16, 32] [1, 1] : tensor<64x128xf32> to tensor<16x32xf32>
        %extracted_slice_1 = tensor.extract_slice %arg1[%arg2, %arg4] [16, 32] [1, 1] : tensor<64x128xf32> to tensor<16x32xf32>
        %extracted_slice_2 = tensor.extract_slice %arg5[%arg2, %arg4] [16, 32] [1, 1] : tensor<64x128xf32> to tensor<16x32xf32>
        %3 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%extracted_slice, %extracted_slice_1 : tensor<16x32xf32>, tensor<16x32xf32>) outs(%extracted_slice_2 : tensor<16x32xf32>) {
        ^bb0(%in: f32, %in_3: f32, %out: f32):
          %4 = arith.addf %in, %in_3 : f32
          linalg.yield %4 : f32
        } -> tensor<16x32xf32>
        %inserted_slice = tensor.insert_slice %3 into %arg5[%arg2, %arg4] [16, 32] [1, 1] : tensor<16x32xf32> into tensor<64x128xf32>
        scf.yield %inserted_slice : tensor<64x128xf32>
      }
      scf.yield %2 : tensor<64x128xf32>
    }
    return %1 : tensor<64x128xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<58x1xf32>, tensor<64x128xf32>) -> tensor<64x128xf32>, sym_name = "pad_generic_static"}> ({
  ^bb0(%arg0: tensor<58x1xf32>, %arg1: tensor<64x128xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 16 : index}> : () -> index
    %3 = "arith.constant"() <{value = 32 : index}> : () -> index
    %4 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %5 = "tensor.dim"(%arg1, %0) : (tensor<64x128xf32>, index) -> index
    %6 = "tensor.dim"(%arg1, %1) : (tensor<64x128xf32>, index) -> index
    %7 = "tensor.pad"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0>, static_high = array<i64: 2, 67>, static_low = array<i64: 4, 60>}> ({
    ^bb0(%arg11: index, %arg12: index):
      "tensor.yield"(%4) : (f32) -> ()
    }) : (tensor<58x1xf32>) -> tensor<64x128xf32>
    %8 = "linalg.fill"(%4, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg9: f32, %arg10: f32):
      "linalg.yield"(%arg9) : (f32) -> ()
    }) : (f32, tensor<64x128xf32>) -> tensor<64x128xf32>
    %9 = "scf.for"(%0, %5, %2, %8) ({
    ^bb0(%arg2: index, %arg3: tensor<64x128xf32>):
      %10 = "scf.for"(%0, %6, %3, %arg3) ({
      ^bb0(%arg4: index, %arg5: tensor<64x128xf32>):
        %11 = "tensor.extract_slice"(%7, %arg2, %arg4) <{operandSegmentSizes = array<i32: 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 16, 32>, static_strides = array<i64: 1, 1>}> : (tensor<64x128xf32>, index, index) -> tensor<16x32xf32>
        %12 = "tensor.extract_slice"(%arg1, %arg2, %arg4) <{operandSegmentSizes = array<i32: 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 16, 32>, static_strides = array<i64: 1, 1>}> : (tensor<64x128xf32>, index, index) -> tensor<16x32xf32>
        %13 = "tensor.extract_slice"(%arg5, %arg2, %arg4) <{operandSegmentSizes = array<i32: 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 16, 32>, static_strides = array<i64: 1, 1>}> : (tensor<64x128xf32>, index, index) -> tensor<16x32xf32>
        %14 = "linalg.generic"(%11, %12, %13) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
        ^bb0(%arg6: f32, %arg7: f32, %arg8: f32):
          %16 = "arith.addf"(%arg6, %arg7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
          "linalg.yield"(%16) : (f32) -> ()
        }) : (tensor<16x32xf32>, tensor<16x32xf32>, tensor<16x32xf32>) -> tensor<16x32xf32>
        %15 = "tensor.insert_slice"(%14, %arg5, %arg2, %arg4) <{operandSegmentSizes = array<i32: 1, 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 16, 32>, static_strides = array<i64: 1, 1>}> : (tensor<16x32xf32>, tensor<64x128xf32>, index, index) -> tensor<64x128xf32>
        "scf.yield"(%15) : (tensor<64x128xf32>) -> ()
      }) : (index, index, index, tensor<64x128xf32>) -> tensor<64x128xf32>
      "scf.yield"(%10) : (tensor<64x128xf32>) -> ()
    }) : (index, index, index, tensor<64x128xf32>) -> tensor<64x128xf32>
    "func.return"(%9) : (tensor<64x128xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_2 {
            input: r#"#map0 = affine_map<(d0, d1)[s0] -> ((d1 - d0) ceildiv s0)>
#map1 = affine_map<(d0, d1)[s0] -> ((d0 - d1) ceildiv s0)>

func.func @init_and_dot(%arg0: tensor<64xf32>, %arg1: tensor<64xf32>, %arg2: tensor<f32>) -> tensor<f32> {
  %c64 = arith.constant 64 : index
  %cst = arith.constant 0.000000e+00 : f32
  %c2 = arith.constant 2 : index
  %c0 = arith.constant 0 : index
  %0 = linalg.fill ins(%cst : f32) outs(%arg2 : tensor<f32>) -> tensor<f32>
  %1 = affine.apply #map0(%c0, %c64)[%c2]
  %2 = bufferization.alloc_tensor(%1) : tensor<?x2xf32>
  %3 = scf.for %arg3 = %c0 to %c64 step %c2 iter_args(%arg4 = %2) -> (tensor<?x2xf32>) {
    %8 = affine.apply #map1(%arg3, %c0)[%c2]
    %9 = tensor.extract_slice %arg1[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
    %10 = tensor.cast %9 : tensor<2xf32> to tensor<?xf32>
    %11 = tensor.pad %10 low[%c0] high[%c0]  {
    ^bb0(%arg5: index):
      tensor.yield %cst : f32
    } : tensor<?xf32> to tensor<2xf32>
    %12 = tensor.insert_slice %11 into %arg4[%8, 0] [1, 2] [1, 1] : tensor<2xf32> into tensor<?x2xf32>
    scf.yield %12 : tensor<?x2xf32>
  }

  // %B = tensor.cast %3 : tensor<?x2xf32> to tensor<*xf32>
  // call @printMemrefF32(%B) : (tensor<*xf32>) -> ()

  %4 = affine.apply #map0(%c0, %c64)[%c2]
  %5 = bufferization.alloc_tensor(%4) : tensor<?x2xf32>
  %6 = scf.for %arg3 = %c0 to %c64 step %c2 iter_args(%arg4 = %5) -> (tensor<?x2xf32>) {
    %8 = affine.apply #map1(%arg3, %c0)[%c2]
    %9 = tensor.extract_slice %arg0[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
    %10 = tensor.cast %9 : tensor<2xf32> to tensor<?xf32>
    %11 = tensor.pad %10 low[%c0] high[%c0]  {
    ^bb0(%arg5: index):
      tensor.yield %cst : f32
    } : tensor<?xf32> to tensor<2xf32>
    %12 = tensor.insert_slice %11 into %arg4[%8, 0] [1, 2] [1, 1] : tensor<2xf32> into tensor<?x2xf32>
    scf.yield %12 : tensor<?x2xf32>
  }

  // %A = tensor.cast %6 : tensor<?x2xf32> to tensor<*xf32>
  // call @printMemrefF32(%A) : (tensor<*xf32>) -> ()

  // %C = tensor.cast %0 : tensor<f32> to tensor<*xf32>
  // call @printMemrefF32(%C) : (tensor<*xf32>) -> ()

  %7 = scf.for %arg3 = %c0 to %c64 step %c2 iter_args(%arg4 = %0) -> (tensor<f32>) {
    %8 = tensor.extract_slice %arg0[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
    %9 = tensor.cast %8 : tensor<2xf32> to tensor<?xf32>
    %10 = tensor.extract_slice %arg1[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
    %11 = tensor.cast %10 : tensor<2xf32> to tensor<?xf32>
    %12 = affine.apply #map1(%arg3, %c0)[%c2]
    %13 = tensor.extract_slice %6[%12, 0] [1, 2] [1, 1] : tensor<?x2xf32> to tensor<2xf32>
    %14 = affine.apply #map1(%arg3, %c0)[%c2]
    %15 = tensor.extract_slice %3[%14, 0] [1, 2] [1, 1] : tensor<?x2xf32> to tensor<2xf32>
    %16 = linalg.dot ins(%13, %15 : tensor<2xf32>, tensor<2xf32>) outs(%arg4 : tensor<f32>) -> tensor<f32>

    // %AA = tensor.cast %13 : tensor<2xf32> to tensor<*xf32>
    // call @printMemrefF32(%AA) : (tensor<*xf32>) -> ()
    // %BB = tensor.cast %15 : tensor<2xf32> to tensor<*xf32>
    // call @printMemrefF32(%BB) : (tensor<*xf32>) -> ()
    // %CC = tensor.cast %16 : tensor<f32> to tensor<*xf32>
    // call @printMemrefF32(%CC) : (tensor<*xf32>) -> ()

    scf.yield %16 : tensor<f32>
  }
  return %7 : tensor<f32>
}

func.func @main() {
  %v0 = arith.constant 0.0 : f32
  %v1 = arith.constant 1.0 : f32
  %v2 = arith.constant 2.0 : f32

  %A = bufferization.alloc_tensor() : tensor<64xf32>
  %B = bufferization.alloc_tensor() : tensor<64xf32>
  %C = bufferization.alloc_tensor() : tensor<f32>
  %AA = linalg.fill ins(%v1 : f32) outs(%A : tensor<64xf32>) -> tensor<64xf32>
  %BB = linalg.fill ins(%v2 : f32) outs(%B : tensor<64xf32>) -> tensor<64xf32>
  %CC = linalg.fill ins(%v0 : f32) outs(%C : tensor<f32>) -> tensor<f32>

  %res = call @init_and_dot(%AA, %BB, %CC) :
    (tensor<64xf32>, tensor<64xf32>, tensor<f32>) -> tensor<f32>

  %res2 = tensor.cast %res: tensor<f32> to tensor<*xf32>

  call @printMemrefF32(%res2) : (tensor<*xf32>) -> ()

  return
}

func.func private @printMemrefF32(tensor<*xf32>) attributes { llvm.emit_c_interface }
"#,
            custom: r#"#map = affine_map<(d0, d1)[s0] -> ((d1 - d0) ceildiv s0)>
#map1 = affine_map<(d0, d1)[s0] -> ((d0 - d1) ceildiv s0)>
module {
  func.func @init_and_dot(%arg0: tensor<64xf32>, %arg1: tensor<64xf32>, %arg2: tensor<f32>) -> tensor<f32> {
    %c64 = arith.constant 64 : index
    %cst = arith.constant 0.000000e+00 : f32
    %c2 = arith.constant 2 : index
    %c0 = arith.constant 0 : index
    %0 = linalg.fill ins(%cst : f32) outs(%arg2 : tensor<f32>) -> tensor<f32>
    %1 = affine.apply #map(%c0, %c64)[%c2]
    %2 = bufferization.alloc_tensor(%1) : tensor<?x2xf32>
    %3 = scf.for %arg3 = %c0 to %c64 step %c2 iter_args(%arg4 = %2) -> (tensor<?x2xf32>) {
      %8 = affine.apply #map1(%arg3, %c0)[%c2]
      %extracted_slice = tensor.extract_slice %arg1[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
      %cast = tensor.cast %extracted_slice : tensor<2xf32> to tensor<?xf32>
      %padded = tensor.pad %cast low[%c0] high[%c0] {
      ^bb0(%arg5: index):
        tensor.yield %cst : f32
      } : tensor<?xf32> to tensor<2xf32>
      %inserted_slice = tensor.insert_slice %padded into %arg4[%8, 0] [1, 2] [1, 1] : tensor<2xf32> into tensor<?x2xf32>
      scf.yield %inserted_slice : tensor<?x2xf32>
    }
    %4 = affine.apply #map(%c0, %c64)[%c2]
    %5 = bufferization.alloc_tensor(%4) : tensor<?x2xf32>
    %6 = scf.for %arg3 = %c0 to %c64 step %c2 iter_args(%arg4 = %5) -> (tensor<?x2xf32>) {
      %8 = affine.apply #map1(%arg3, %c0)[%c2]
      %extracted_slice = tensor.extract_slice %arg0[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
      %cast = tensor.cast %extracted_slice : tensor<2xf32> to tensor<?xf32>
      %padded = tensor.pad %cast low[%c0] high[%c0] {
      ^bb0(%arg5: index):
        tensor.yield %cst : f32
      } : tensor<?xf32> to tensor<2xf32>
      %inserted_slice = tensor.insert_slice %padded into %arg4[%8, 0] [1, 2] [1, 1] : tensor<2xf32> into tensor<?x2xf32>
      scf.yield %inserted_slice : tensor<?x2xf32>
    }
    %7 = scf.for %arg3 = %c0 to %c64 step %c2 iter_args(%arg4 = %0) -> (tensor<f32>) {
      %extracted_slice = tensor.extract_slice %arg0[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
      %cast = tensor.cast %extracted_slice : tensor<2xf32> to tensor<?xf32>
      %extracted_slice_0 = tensor.extract_slice %arg1[%arg3] [2] [1] : tensor<64xf32> to tensor<2xf32>
      %cast_1 = tensor.cast %extracted_slice_0 : tensor<2xf32> to tensor<?xf32>
      %8 = affine.apply #map1(%arg3, %c0)[%c2]
      %extracted_slice_2 = tensor.extract_slice %6[%8, 0] [1, 2] [1, 1] : tensor<?x2xf32> to tensor<2xf32>
      %9 = affine.apply #map1(%arg3, %c0)[%c2]
      %extracted_slice_3 = tensor.extract_slice %3[%9, 0] [1, 2] [1, 1] : tensor<?x2xf32> to tensor<2xf32>
      %10 = linalg.dot ins(%extracted_slice_2, %extracted_slice_3 : tensor<2xf32>, tensor<2xf32>) outs(%arg4 : tensor<f32>) -> tensor<f32>
      scf.yield %10 : tensor<f32>
    }
    return %7 : tensor<f32>
  }
  func.func @main() {
    %cst = arith.constant 0.000000e+00 : f32
    %cst_0 = arith.constant 1.000000e+00 : f32
    %cst_1 = arith.constant 2.000000e+00 : f32
    %0 = bufferization.alloc_tensor() : tensor<64xf32>
    %1 = bufferization.alloc_tensor() : tensor<64xf32>
    %2 = bufferization.alloc_tensor() : tensor<f32>
    %3 = linalg.fill ins(%cst_0 : f32) outs(%0 : tensor<64xf32>) -> tensor<64xf32>
    %4 = linalg.fill ins(%cst_1 : f32) outs(%1 : tensor<64xf32>) -> tensor<64xf32>
    %5 = linalg.fill ins(%cst : f32) outs(%2 : tensor<f32>) -> tensor<f32>
    %6 = call @init_and_dot(%3, %4, %5) : (tensor<64xf32>, tensor<64xf32>, tensor<f32>) -> tensor<f32>
    %cast = tensor.cast %6 : tensor<f32> to tensor<*xf32>
    call @printMemrefF32(%cast) : (tensor<*xf32>) -> ()
    return
  }
  func.func private @printMemrefF32(tensor<*xf32>) attributes {llvm.emit_c_interface}
}

"#,
            generic: r#"#map = affine_map<(d0, d1)[s0] -> ((d1 - d0) ceildiv s0)>
#map1 = affine_map<(d0, d1)[s0] -> ((d0 - d1) ceildiv s0)>
#map2 = affine_map<(d0) -> (d0)>
#map3 = affine_map<(d0) -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>, tensor<64xf32>, tensor<f32>) -> tensor<f32>, sym_name = "init_and_dot"}> ({
  ^bb0(%arg6: tensor<64xf32>, %arg7: tensor<64xf32>, %arg8: tensor<f32>):
    %11 = "arith.constant"() <{value = 64 : index}> : () -> index
    %12 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %13 = "arith.constant"() <{value = 2 : index}> : () -> index
    %14 = "arith.constant"() <{value = 0 : index}> : () -> index
    %15 = "linalg.fill"(%12, %arg8) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg20: f32, %arg21: f32):
      "linalg.yield"(%arg20) : (f32) -> ()
    }) : (f32, tensor<f32>) -> tensor<f32>
    %16 = "affine.apply"(%14, %11, %13) <{map = #map}> : (index, index, index) -> index
    %17 = "bufferization.alloc_tensor"(%16) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (index) -> tensor<?x2xf32>
    %18 = "scf.for"(%14, %11, %13, %17) ({
    ^bb0(%arg17: index, %arg18: tensor<?x2xf32>):
      %39 = "affine.apply"(%arg17, %14, %13) <{map = #map1}> : (index, index, index) -> index
      %40 = "tensor.extract_slice"(%arg7, %arg17) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 2>, static_strides = array<i64: 1>}> : (tensor<64xf32>, index) -> tensor<2xf32>
      %41 = "tensor.cast"(%40) : (tensor<2xf32>) -> tensor<?xf32>
      %42 = "tensor.pad"(%41, %14, %14) <{operandSegmentSizes = array<i32: 1, 1, 1>, static_high = array<i64: -9223372036854775808>, static_low = array<i64: -9223372036854775808>}> ({
      ^bb0(%arg19: index):
        "tensor.yield"(%12) : (f32) -> ()
      }) : (tensor<?xf32>, index, index) -> tensor<2xf32>
      %43 = "tensor.insert_slice"(%42, %arg18, %39) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: 1, 2>, static_strides = array<i64: 1, 1>}> : (tensor<2xf32>, tensor<?x2xf32>, index) -> tensor<?x2xf32>
      "scf.yield"(%43) : (tensor<?x2xf32>) -> ()
    }) : (index, index, index, tensor<?x2xf32>) -> tensor<?x2xf32>
    %19 = "affine.apply"(%14, %11, %13) <{map = #map}> : (index, index, index) -> index
    %20 = "bufferization.alloc_tensor"(%19) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (index) -> tensor<?x2xf32>
    %21 = "scf.for"(%14, %11, %13, %20) ({
    ^bb0(%arg14: index, %arg15: tensor<?x2xf32>):
      %34 = "affine.apply"(%arg14, %14, %13) <{map = #map1}> : (index, index, index) -> index
      %35 = "tensor.extract_slice"(%arg6, %arg14) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 2>, static_strides = array<i64: 1>}> : (tensor<64xf32>, index) -> tensor<2xf32>
      %36 = "tensor.cast"(%35) : (tensor<2xf32>) -> tensor<?xf32>
      %37 = "tensor.pad"(%36, %14, %14) <{operandSegmentSizes = array<i32: 1, 1, 1>, static_high = array<i64: -9223372036854775808>, static_low = array<i64: -9223372036854775808>}> ({
      ^bb0(%arg16: index):
        "tensor.yield"(%12) : (f32) -> ()
      }) : (tensor<?xf32>, index, index) -> tensor<2xf32>
      %38 = "tensor.insert_slice"(%37, %arg15, %34) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: 1, 2>, static_strides = array<i64: 1, 1>}> : (tensor<2xf32>, tensor<?x2xf32>, index) -> tensor<?x2xf32>
      "scf.yield"(%38) : (tensor<?x2xf32>) -> ()
    }) : (index, index, index, tensor<?x2xf32>) -> tensor<?x2xf32>
    %22 = "scf.for"(%14, %11, %13, %15) ({
    ^bb0(%arg9: index, %arg10: tensor<f32>):
      %23 = "tensor.extract_slice"(%arg6, %arg9) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 2>, static_strides = array<i64: 1>}> : (tensor<64xf32>, index) -> tensor<2xf32>
      %24 = "tensor.cast"(%23) : (tensor<2xf32>) -> tensor<?xf32>
      %25 = "tensor.extract_slice"(%arg7, %arg9) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: 2>, static_strides = array<i64: 1>}> : (tensor<64xf32>, index) -> tensor<2xf32>
      %26 = "tensor.cast"(%25) : (tensor<2xf32>) -> tensor<?xf32>
      %27 = "affine.apply"(%arg9, %14, %13) <{map = #map1}> : (index, index, index) -> index
      %28 = "tensor.extract_slice"(%21, %27) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: 1, 2>, static_strides = array<i64: 1, 1>}> : (tensor<?x2xf32>, index) -> tensor<2xf32>
      %29 = "affine.apply"(%arg9, %14, %13) <{map = #map1}> : (index, index, index) -> index
      %30 = "tensor.extract_slice"(%18, %29) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: 1, 2>, static_strides = array<i64: 1, 1>}> : (tensor<?x2xf32>, index) -> tensor<2xf32>
      %31 = "linalg.dot"(%28, %30, %arg10) <{operandSegmentSizes = array<i32: 2, 1>}> ({
      ^bb0(%arg11: f32, %arg12: f32, %arg13: f32):
        %32 = "arith.mulf"(%arg11, %arg12) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        %33 = "arith.addf"(%arg13, %32) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
        "linalg.yield"(%33) : (f32) -> ()
      }) {linalg.memoized_indexing_maps = [#map2, #map2, #map3]} : (tensor<2xf32>, tensor<2xf32>, tensor<f32>) -> tensor<f32>
      "scf.yield"(%31) : (tensor<f32>) -> ()
    }) : (index, index, index, tensor<f32>) -> tensor<f32>
    "func.return"(%22) : (tensor<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %3 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<64xf32>
    %4 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<64xf32>
    %5 = "bufferization.alloc_tensor"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> tensor<f32>
    %6 = "linalg.fill"(%1, %3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<64xf32>) -> tensor<64xf32>
    %7 = "linalg.fill"(%2, %4) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32, tensor<64xf32>) -> tensor<64xf32>
    %8 = "linalg.fill"(%0, %5) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg0: f32, %arg1: f32):
      "linalg.yield"(%arg0) : (f32) -> ()
    }) : (f32, tensor<f32>) -> tensor<f32>
    %9 = "func.call"(%6, %7, %8) <{callee = @init_and_dot}> : (tensor<64xf32>, tensor<64xf32>, tensor<f32>) -> tensor<f32>
    %10 = "tensor.cast"(%9) : (tensor<f32>) -> tensor<*xf32>
    "func.call"(%10) <{callee = @printMemrefF32}> : (tensor<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<*xf32>) -> (), sym_name = "printMemrefF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_3 {
            input: r#"func.func @scf_for_yield_alias_of_non_equivalent(%sz: index) -> tensor<?xf32> {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %cst = arith.constant 5.0 : f32

  %0 = tensor.generate %sz {
  ^bb0(%i: index):
    tensor.yield %cst : f32
  } : tensor<?xf32>

  // A copy is inserted because %t is used inside the loop.
  %r = scf.for %iv = %c0 to %sz step %c1 iter_args(%t = %0) -> tensor<?xf32> {
    %iv_sub = arith.subi %iv, %c1 : index
    %ll = tensor.extract_slice %0[%iv_sub][%sz][1] : tensor<?xf32> to tensor<?xf32>
    %l = tensor.extract %ll[%c0] : tensor<?xf32>
    %double = arith.mulf %cst, %l : f32
    %s = tensor.insert %double into %t[%iv] : tensor<?xf32>
    scf.yield %s : tensor<?xf32>
  }

  return %r : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @scf_for_yield_alias_of_non_equivalent(%arg0: index) -> tensor<?xf32> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %cst = arith.constant 5.000000e+00 : f32
    %generated = tensor.generate %arg0 {
    ^bb0(%arg1: index):
      tensor.yield %cst : f32
    } : tensor<?xf32>
    %0 = scf.for %arg1 = %c0 to %arg0 step %c1 iter_args(%arg2 = %generated) -> (tensor<?xf32>) {
      %1 = arith.subi %arg1, %c1 : index
      %extracted_slice = tensor.extract_slice %generated[%1] [%arg0] [1] : tensor<?xf32> to tensor<?xf32>
      %extracted = tensor.extract %extracted_slice[%c0] : tensor<?xf32>
      %2 = arith.mulf %cst, %extracted : f32
      %inserted = tensor.insert %2 into %arg2[%arg1] : tensor<?xf32>
      scf.yield %inserted : tensor<?xf32>
    }
    return %0 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> tensor<?xf32>, sym_name = "scf_for_yield_alias_of_non_equivalent"}> ({
  ^bb0(%arg0: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "arith.constant"() <{value = 5.000000e+00 : f32}> : () -> f32
    %3 = "tensor.generate"(%arg0) ({
    ^bb0(%arg3: index):
      "tensor.yield"(%2) : (f32) -> ()
    }) : (index) -> tensor<?xf32>
    %4 = "scf.for"(%0, %arg0, %1, %3) ({
    ^bb0(%arg1: index, %arg2: tensor<?xf32>):
      %5 = "arith.subi"(%arg1, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %6 = "tensor.extract_slice"(%3, %5, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>, static_offsets = array<i64: -9223372036854775808>, static_sizes = array<i64: -9223372036854775808>, static_strides = array<i64: 1>}> : (tensor<?xf32>, index, index) -> tensor<?xf32>
      %7 = "tensor.extract"(%6, %0) : (tensor<?xf32>, index) -> f32
      %8 = "arith.mulf"(%2, %7) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %9 = "tensor.insert"(%8, %arg2, %arg1) : (f32, tensor<?xf32>, index) -> tensor<?xf32>
      "scf.yield"(%9) : (tensor<?xf32>) -> ()
    }) : (index, index, index, tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%4) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_4 {
            input: r#"// The test below checks concat op reification. In the first case, no cast is inserted while on the second a cast gets inserted.
func.func @concat_reification(%arg0: tensor<4x7x3xf32>, %arg1 : tensor<4x4x3xf32>, %arg2: tensor<?x?x?xf32>)
  -> (tensor<4x11x3xf32>, tensor<?x?x?xf32>) {
  %1 = tensor.concat dim(1) %arg0, %arg1 : (tensor<4x7x3xf32>, tensor<4x4x3xf32>) -> tensor<4x11x3xf32>
  %2 = tensor.concat dim(2) %arg0, %arg2 : (tensor<4x7x3xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
  return %1, %2 : tensor<4x11x3xf32>, tensor<?x?x?xf32>
}

func.func @pad_reification(%cst : f32, %idx : index, %t: tensor<64x?x64xf32>) -> tensor<1x?x64xf32> {
  %pad_amt = affine.apply affine_map<(d0) -> (-d0 + 256)>(%idx)
  %es = tensor.extract_slice %t[0, 0, 0] [1, %idx, 64] [1, 1, 1] 
    : tensor<64x?x64xf32> to tensor<1x?x64xf32>

  %padded = tensor.pad %es low[0, 0, 0] high[0, %pad_amt, 0] {
    ^bb0(%a: index, %b: index, %c: index):
    tensor.yield %cst : f32
  } : tensor<1x?x64xf32> to tensor<1x?x64xf32>

  return %padded : tensor<1x?x64xf32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (-d0 + 256)>
module {
  func.func @concat_reification(%arg0: tensor<4x7x3xf32>, %arg1: tensor<4x4x3xf32>, %arg2: tensor<?x?x?xf32>) -> (tensor<4x11x3xf32>, tensor<?x?x?xf32>) {
    %concat = tensor.concat dim(1) %arg0, %arg1 : (tensor<4x7x3xf32>, tensor<4x4x3xf32>) -> tensor<4x11x3xf32>
    %concat_0 = tensor.concat dim(2) %arg0, %arg2 : (tensor<4x7x3xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    return %concat, %concat_0 : tensor<4x11x3xf32>, tensor<?x?x?xf32>
  }
  func.func @pad_reification(%arg0: f32, %arg1: index, %arg2: tensor<64x?x64xf32>) -> tensor<1x?x64xf32> {
    %0 = affine.apply #map(%arg1)
    %extracted_slice = tensor.extract_slice %arg2[0, 0, 0] [1, %arg1, 64] [1, 1, 1] : tensor<64x?x64xf32> to tensor<1x?x64xf32>
    %padded = tensor.pad %extracted_slice low[0, 0, 0] high[0, %0, 0] {
    ^bb0(%arg3: index, %arg4: index, %arg5: index):
      tensor.yield %arg0 : f32
    } : tensor<1x?x64xf32> to tensor<1x?x64xf32>
    return %padded : tensor<1x?x64xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (-d0 + 256)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x7x3xf32>, tensor<4x4x3xf32>, tensor<?x?x?xf32>) -> (tensor<4x11x3xf32>, tensor<?x?x?xf32>), sym_name = "concat_reification"}> ({
  ^bb0(%arg6: tensor<4x7x3xf32>, %arg7: tensor<4x4x3xf32>, %arg8: tensor<?x?x?xf32>):
    %3 = "tensor.concat"(%arg6, %arg7) <{dim = 1 : i64}> : (tensor<4x7x3xf32>, tensor<4x4x3xf32>) -> tensor<4x11x3xf32>
    %4 = "tensor.concat"(%arg6, %arg8) <{dim = 2 : i64}> : (tensor<4x7x3xf32>, tensor<?x?x?xf32>) -> tensor<?x?x?xf32>
    "func.return"(%3, %4) : (tensor<4x11x3xf32>, tensor<?x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, index, tensor<64x?x64xf32>) -> tensor<1x?x64xf32>, sym_name = "pad_reification"}> ({
  ^bb0(%arg0: f32, %arg1: index, %arg2: tensor<64x?x64xf32>):
    %0 = "affine.apply"(%arg1) <{map = #map}> : (index) -> index
    %1 = "tensor.extract_slice"(%arg2, %arg1) <{operandSegmentSizes = array<i32: 1, 0, 1, 0>, static_offsets = array<i64: 0, 0, 0>, static_sizes = array<i64: 1, -9223372036854775808, 64>, static_strides = array<i64: 1, 1, 1>}> : (tensor<64x?x64xf32>, index) -> tensor<1x?x64xf32>
    %2 = "tensor.pad"(%1, %0) <{operandSegmentSizes = array<i32: 1, 0, 1>, static_high = array<i64: 0, -9223372036854775808, 0>, static_low = array<i64: 0, 0, 0>}> ({
    ^bb0(%arg3: index, %arg4: index, %arg5: index):
      "tensor.yield"(%arg0) : (f32) -> ()
    }) : (tensor<1x?x64xf32>, index) -> tensor<1x?x64xf32>
    "func.return"(%2) : (tensor<1x?x64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_5 {
            input: r#"// For unpack op, by default lowerUnpadLikeWithExtractSlice = true, which generates extract_slice and blocks fusion.
// In below testcase, tensor.extract_slice as a consumer operation cannot be fused into the scf.forall loop.
module {
  func.func @fuse_unpack_as_consumer_blocked_by_extract_slice(%src: tensor<4x4x128x256xf32>, %other: tensor<4x4x128x256xf32>)
      -> tensor<128x256xf32> {
    %out = tensor.empty() : tensor<1x1x128x256xf32>
    %res = linalg.generic
        {indexing_maps = [affine_map<(i, j, k, l) -> (i, j, k, l)>,
                          affine_map<(i, j, k, l) -> (i, j, k, l)>,
                          affine_map<(i, j, k, l) -> (0, 0, k, l)>],
         iterator_types = ["parallel", "parallel", "parallel", "parallel"]}
        ins(%src, %other: tensor<4x4x128x256xf32>, tensor<4x4x128x256xf32>)
        outs(%out: tensor<1x1x128x256xf32>) {
      ^bb0(%unpack_elem: f32, %other_elem: f32, %out_elem: f32):
        %r = arith.addf %unpack_elem, %other_elem : f32
        linalg.yield %r : f32
    } -> tensor<1x1x128x256xf32>

    %dest = tensor.empty() : tensor<128x256xf32>
    %unpack = linalg.unpack %res inner_dims_pos = [0, 1] inner_tiles = [128, 256]
        into %dest : tensor<1x1x128x256xf32> -> tensor<128x256xf32>

    return %unpack : tensor<128x256xf32>
  }

  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
      // Find and lower unpack operation.
      %unpack = transform.structured.match ops{["linalg.unpack"]} in %arg1
          : (!transform.any_op) -> !transform.op<"linalg.unpack">
      transform.structured.lower_unpack %unpack
        : (!transform.op<"linalg.unpack">)
        -> (!transform.op<"tensor.empty">,
            !transform.op<"linalg.transpose">,
            !transform.op<"tensor.collapse_shape">,
            !transform.op<"tensor.extract_slice">,
            !transform.op<"linalg.copy">)

      %root = transform.structured.match ops{["linalg.generic"]} in %arg1
          : (!transform.any_op) -> !transform.any_op
      // Tile the lialg operation with parallel forall loop tiling [4, 4].
      %tiled_op, %forall_op = transform.structured.tile_using_forall %root num_threads [4, 4]
          : (!transform.any_op) -> (!transform.any_op, !transform.any_op)

      // Fuse the consumer operation into the tiled loop.
      %slice_op = transform.structured.match ops{["tensor.parallel_insert_slice"]} in %forall_op
          : (!transform.any_op) -> !transform.op<"tensor.parallel_insert_slice">
      // Note that we cannot apply transform.test.fuse_consumer_using_slice here because the extract_slice
      // is not qualified consumer operation. Forcing this will yeild "could not fetch consumer
      // to fuse" error.
      transform.yield
    }
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2, d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (0, 0, d2, d3)>
module {
  func.func @fuse_unpack_as_consumer_blocked_by_extract_slice(%arg0: tensor<4x4x128x256xf32>, %arg1: tensor<4x4x128x256xf32>) -> tensor<128x256xf32> {
    %0 = tensor.empty() : tensor<1x1x128x256xf32>
    %1 = linalg.generic {indexing_maps = [#map, #map, #map1], iterator_types = ["parallel", "parallel", "parallel", "parallel"]} ins(%arg0, %arg1 : tensor<4x4x128x256xf32>, tensor<4x4x128x256xf32>) outs(%0 : tensor<1x1x128x256xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %3 = arith.addf %in, %in_0 : f32
      linalg.yield %3 : f32
    } -> tensor<1x1x128x256xf32>
    %2 = tensor.empty() : tensor<128x256xf32>
    %unpack = linalg.unpack %1 inner_dims_pos = [0, 1] inner_tiles = [128, 256] into %2 : tensor<1x1x128x256xf32> -> tensor<128x256xf32>
    return %unpack : tensor<128x256xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["linalg.unpack"]} in %arg0 : (!transform.any_op) -> !transform.op<"linalg.unpack">
      %empty_op, %transpose_op, %collapse_shape_op, %extract_slice_op, %copy_op = transform.structured.lower_unpack %0 : (!transform.op<"linalg.unpack">) -> (!transform.op<"tensor.empty">, !transform.op<"linalg.transpose">, !transform.op<"tensor.collapse_shape">, !transform.op<"tensor.extract_slice">, !transform.op<"linalg.copy">)
      %1 = transform.structured.match ops{["linalg.generic"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %tiled_op, %forall_op = transform.structured.tile_using_forall %1 num_threads [4, 4] : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %2 = transform.structured.match ops{["tensor.parallel_insert_slice"]} in %forall_op : (!transform.any_op) -> !transform.op<"tensor.parallel_insert_slice">
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d1, d2, d3)>
#map1 = affine_map<(d0, d1, d2, d3) -> (0, 0, d2, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x4x128x256xf32>, tensor<4x4x128x256xf32>) -> tensor<128x256xf32>, sym_name = "fuse_unpack_as_consumer_blocked_by_extract_slice"}> ({
  ^bb0(%arg1: tensor<4x4x128x256xf32>, %arg2: tensor<4x4x128x256xf32>):
    %5 = "tensor.empty"() : () -> tensor<1x1x128x256xf32>
    %6 = "linalg.generic"(%arg1, %arg2, %5) <{indexing_maps = [#map, #map, #map1], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      %9 = "arith.addf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%9) : (f32) -> ()
    }) : (tensor<4x4x128x256xf32>, tensor<4x4x128x256xf32>, tensor<1x1x128x256xf32>) -> tensor<1x1x128x256xf32>
    %7 = "tensor.empty"() : () -> tensor<128x256xf32>
    %8 = "linalg.unpack"(%6, %7) <{inner_dims_pos = array<i64: 0, 1>, static_inner_tiles = array<i64: 128, 256>}> {operandSegmentSizes = array<i32: 1, 1, 0, 0>} : (tensor<1x1x128x256xf32>, tensor<128x256xf32>) -> tensor<128x256xf32>
    "func.return"(%8) : (tensor<128x256xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.unpack"]}> : (!transform.any_op) -> !transform.op<"linalg.unpack">
      %1:5 = "transform.structured.lower_unpack"(%0) <{lowerUnpadLikeWithExtractSlice = true}> : (!transform.op<"linalg.unpack">) -> (!transform.op<"tensor.empty">, !transform.op<"linalg.transpose">, !transform.op<"tensor.collapse_shape">, !transform.op<"tensor.extract_slice">, !transform.op<"linalg.copy">)
      %2 = "transform.structured.match"(%arg0) <{ops = ["linalg.generic"]}> : (!transform.any_op) -> !transform.any_op
      %3:2 = "transform.structured.tile_using_forall"(%2) <{operandSegmentSizes = array<i32: 1, 0, 0, 0, 0>, static_num_threads = array<i64: 4, 4>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %4 = "transform.structured.match"(%3#1) <{ops = ["tensor.parallel_insert_slice"]}> : (!transform.any_op) -> !transform.op<"tensor.parallel_insert_slice">
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_6 {
            input: r#"//--------------------------------------------------------------------------------------------------
// WHEN CREATING A NEW TEST, PLEASE JUST COPY & PASTE WITHOUT EDITS.
//
// Set-up that's shared across all tests in this directory. In principle, this
// config could be moved to lit.local.cfg. However, there are downstream users that
//  do not use these LIT config files. Hence why this is kept inline.
//
// DEFINE: %{sparsifier_opts} = enable-runtime-library=true
// DEFINE: %{sparsifier_opts_sve} = enable-arm-sve=true %{sparsifier_opts}
// DEFINE: %{compile} = mlir-opt %s --sparsifier="%{sparsifier_opts}"
// DEFINE: %{compile_sve} = mlir-opt %s --sparsifier="%{sparsifier_opts_sve}"
// DEFINE: %{run_libs} = -shared-libs=%mlir_c_runner_utils,%mlir_runner_utils
// DEFINE: %{run_libs_sve} = -shared-libs=%native_mlir_runner_utils,%native_mlir_c_runner_utils
// DEFINE: %{run_opts} = -e main -entry-point-result=void
// DEFINE: %{run} = mlir-runner %{run_opts} %{run_libs}
// DEFINE: %{run_sve} = %mcr_aarch64_cmd --march=aarch64 --mattr="+sve" %{run_opts} %{run_libs_sve}
//
// DEFINE: %{env} =
//--------------------------------------------------------------------------------------------------

//
// Do the same run, but now with direct IR generation.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false
//
// Do the same run, but now with direct IR generation and vectorization.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false vl=2 reassociate-fp-reductions=true enable-index-optimizations=true
//
// Do the same run, but now with direct IR generation and VLA vectorization.


#COO_2D = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton), posWidth = 32, crdWidth = 32 }>
#COO_3D = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : compressed(nonunique), d1 : singleton(nonunique), d2 : singleton), posWidth = 32, crdWidth = 32 }>

module {
  func.func private @printMemref3dF32(%ptr : tensor<?x?x?xf32> {bufferization.access = "read"}) attributes { llvm.emit_c_interface }
  func.func private @printMemref2dF32(%ptr : tensor<?x?xf32> {bufferization.access = "read"}) attributes { llvm.emit_c_interface }

  func.func @test_sparse_rhs(%arg0: tensor<5x6xf32>, %arg1: tensor<6x2x3xf32, #COO_3D>) -> tensor<?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg1 [[0], [1, 2]] : tensor<6x2x3xf32, #COO_3D> into tensor<6x6xf32, #COO_2D>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32>, tensor<6x6xf32, #COO_2D>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5,2,3]: tensor<5x6xf32> into tensor<5x2x3xf32>
    %ret1 = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>

    // Note: tensor.collapse_shape is a metadata-only operation on dense tensors
    // but requires reallocation on sparse tensors.
    bufferization.dealloc_tensor %collapsed : tensor<6x6xf32, #COO_2D>

    return %ret1 : tensor<?x?x?xf32>
  }

  func.func @test_sparse_all(%arg0: tensor<5x6xf32, #COO_2D>, %arg1: tensor<6x2x3xf32, #COO_3D>) -> tensor<?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg1 [[0], [1, 2]] : tensor<6x2x3xf32, #COO_3D> into tensor<6x6xf32, #COO_2D>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32, #COO_2D>, tensor<6x6xf32, #COO_2D>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5,2,3]: tensor<5x6xf32> into tensor<5x2x3xf32>
    %ret1 = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>

    // Note: tensor.collapse_shape is a metadata-only operation on dense tensors
    // but requires reallocation on sparse tensors.
    bufferization.dealloc_tensor %collapsed : tensor<6x6xf32, #COO_2D>

    return %ret1 : tensor<?x?x?xf32>
  }

  func.func @test_dense(%arg0: tensor<5x6xf32>, %arg1: tensor<6x2x3xf32>) -> tensor<?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg1 [[0], [1, 2]] : tensor<6x2x3xf32> into tensor<6x6xf32>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32>, tensor<6x6xf32>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5,2,3]: tensor<5x6xf32> into tensor<5x2x3xf32>
    %ret1 = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>
    return %ret1 :  tensor<?x?x?xf32>
  }

  func.func @test_sparse_all_2(%arg0: tensor<5x6xf32, #COO_2D>, %arg1: tensor<2x3x6xf32, #COO_3D>) -> tensor<?x?x?xf32> {
    // collapse the first two level this time, as this is the level requires coiterations.
    %collapsed = tensor.collapse_shape %arg1 [[0, 1], [2]] : tensor<2x3x6xf32, #COO_3D> into tensor<6x6xf32, #COO_2D>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32, #COO_2D>, tensor<6x6xf32, #COO_2D>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5,2,3]: tensor<5x6xf32> into tensor<5x2x3xf32>
    %ret1 = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>

    // Note: tensor.collapse_shape is a metadata-only operation on dense tensors
    // but requires reallocation on sparse tensors.
    bufferization.dealloc_tensor %collapsed : tensor<6x6xf32, #COO_2D>

    return %ret1 : tensor<?x?x?xf32>
  }


  func.func @main() {
    // Setup two sparse vectors.
    %d1 = arith.constant sparse<
        [ [0, 0], [1, 1], [2, 2], [2, 3], [4, 5] ],
          [1.0,      2.0,    3.0,    4.0,   5.0]
    > : tensor<5x6xf32>

    %d2 = arith.constant sparse<
      [ [0, 0, 0], [1, 1, 1], [2, 1, 1] ],
        [     6.0,       7.0,      8.0]
    > : tensor<6x2x3xf32>
    %shape = arith.constant dense<[2, 3, 6]> : tensor<3xi32>

    %d3 = tensor.reshape %d2(%shape): (tensor<6x2x3xf32>, tensor<3xi32>) -> tensor<2x3x6xf32>
    %s1 = sparse_tensor.convert %d1 : tensor<5x6xf32> to tensor<5x6xf32, #COO_2D>
    %s2 = sparse_tensor.convert %d2 : tensor<6x2x3xf32> to tensor<6x2x3xf32, #COO_3D>
    %s3 = sparse_tensor.convert %d3 : tensor<2x3x6xf32> to tensor<2x3x6xf32, #COO_3D>

    %do1 = call @test_dense(%d1, %d2) : (tensor<5x6xf32>, tensor<6x2x3xf32>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%do1) : (tensor<?x?x?xf32>) -> ()

    // Same results.
    %so1 = call @test_sparse_rhs(%d1, %s2): (tensor<5x6xf32>, tensor<6x2x3xf32, #COO_3D>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%so1) : (tensor<?x?x?xf32>) -> ()

    // Same results.
    %so2 = call @test_sparse_all(%s1, %s2): (tensor<5x6xf32, #COO_2D>, tensor<6x2x3xf32, #COO_3D>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%so2) : (tensor<?x?x?xf32>) -> ()

    // Same results.
    %so3 = call @test_sparse_all_2(%s1, %s3): (tensor<5x6xf32, #COO_2D>, tensor<2x3x6xf32, #COO_3D>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%so2) : (tensor<?x?x?xf32>) -> ()

    bufferization.dealloc_tensor %s1 : tensor<5x6xf32, #COO_2D>
    bufferization.dealloc_tensor %s2 : tensor<6x2x3xf32, #COO_3D>
    bufferization.dealloc_tensor %s3 : tensor<2x3x6xf32, #COO_3D>
    bufferization.dealloc_tensor %do1 : tensor<?x?x?xf32>
    bufferization.dealloc_tensor %so1 : tensor<?x?x?xf32>
    bufferization.dealloc_tensor %so2 : tensor<?x?x?xf32>
    bufferization.dealloc_tensor %so3 : tensor<?x?x?xf32>

    return
  }
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : compressed(nonunique), d1 : singleton(nonunique), d2 : singleton), posWidth = 32, crdWidth = 32 }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton), posWidth = 32, crdWidth = 32 }>
module {
  func.func private @printMemref3dF32(tensor<?x?x?xf32> {bufferization.access = "read"}) attributes {llvm.emit_c_interface}
  func.func private @printMemref2dF32(tensor<?x?xf32> {bufferization.access = "read"}) attributes {llvm.emit_c_interface}
  func.func @test_sparse_rhs(%arg0: tensor<5x6xf32>, %arg1: tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg1 [[0], [1, 2]] : tensor<6x2x3xf32, #sparse> into tensor<6x6xf32, #sparse1>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32>, tensor<6x6xf32, #sparse1>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5, 2, 3] : tensor<5x6xf32> into tensor<5x2x3xf32>
    %cast = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>
    bufferization.dealloc_tensor %collapsed : tensor<6x6xf32, #sparse1>
    return %cast : tensor<?x?x?xf32>
  }
  func.func @test_sparse_all(%arg0: tensor<5x6xf32, #sparse1>, %arg1: tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg1 [[0], [1, 2]] : tensor<6x2x3xf32, #sparse> into tensor<6x6xf32, #sparse1>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32, #sparse1>, tensor<6x6xf32, #sparse1>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5, 2, 3] : tensor<5x6xf32> into tensor<5x2x3xf32>
    %cast = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>
    bufferization.dealloc_tensor %collapsed : tensor<6x6xf32, #sparse1>
    return %cast : tensor<?x?x?xf32>
  }
  func.func @test_dense(%arg0: tensor<5x6xf32>, %arg1: tensor<6x2x3xf32>) -> tensor<?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg1 [[0], [1, 2]] : tensor<6x2x3xf32> into tensor<6x6xf32>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32>, tensor<6x6xf32>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5, 2, 3] : tensor<5x6xf32> into tensor<5x2x3xf32>
    %cast = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>
    return %cast : tensor<?x?x?xf32>
  }
  func.func @test_sparse_all_2(%arg0: tensor<5x6xf32, #sparse1>, %arg1: tensor<2x3x6xf32, #sparse>) -> tensor<?x?x?xf32> {
    %collapsed = tensor.collapse_shape %arg1 [[0, 1], [2]] : tensor<2x3x6xf32, #sparse> into tensor<6x6xf32, #sparse1>
    %0 = tensor.empty() : tensor<5x6xf32>
    %cst = arith.constant 0.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %2 = linalg.matmul ins(%arg0, %collapsed : tensor<5x6xf32, #sparse1>, tensor<6x6xf32, #sparse1>) outs(%1 : tensor<5x6xf32>) -> tensor<5x6xf32>
    %expanded = tensor.expand_shape %2 [[0], [1, 2]] output_shape [5, 2, 3] : tensor<5x6xf32> into tensor<5x2x3xf32>
    %cast = tensor.cast %expanded : tensor<5x2x3xf32> to tensor<?x?x?xf32>
    bufferization.dealloc_tensor %collapsed : tensor<6x6xf32, #sparse1>
    return %cast : tensor<?x?x?xf32>
  }
  func.func @main() {
    %cst = arith.constant sparse<[[0, 0], [1, 1], [2, 2], [2, 3], [4, 5]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00]> : tensor<5x6xf32>
    %cst_0 = arith.constant sparse<[[0, 0, 0], [1, 1, 1], [2, 1, 1]], [6.000000e+00, 7.000000e+00, 8.000000e+00]> : tensor<6x2x3xf32>
    %cst_1 = arith.constant dense<[2, 3, 6]> : tensor<3xi32>
    %reshape = tensor.reshape %cst_0(%cst_1) : (tensor<6x2x3xf32>, tensor<3xi32>) -> tensor<2x3x6xf32>
    %0 = sparse_tensor.convert %cst : tensor<5x6xf32> to tensor<5x6xf32, #sparse1>
    %1 = sparse_tensor.convert %cst_0 : tensor<6x2x3xf32> to tensor<6x2x3xf32, #sparse>
    %2 = sparse_tensor.convert %reshape : tensor<2x3x6xf32> to tensor<2x3x6xf32, #sparse>
    %3 = call @test_dense(%cst, %cst_0) : (tensor<5x6xf32>, tensor<6x2x3xf32>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%3) : (tensor<?x?x?xf32>) -> ()
    %4 = call @test_sparse_rhs(%cst, %1) : (tensor<5x6xf32>, tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%4) : (tensor<?x?x?xf32>) -> ()
    %5 = call @test_sparse_all(%0, %1) : (tensor<5x6xf32, #sparse1>, tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%5) : (tensor<?x?x?xf32>) -> ()
    %6 = call @test_sparse_all_2(%0, %2) : (tensor<5x6xf32, #sparse1>, tensor<2x3x6xf32, #sparse>) -> tensor<?x?x?xf32>
    call @printMemref3dF32(%5) : (tensor<?x?x?xf32>) -> ()
    bufferization.dealloc_tensor %0 : tensor<5x6xf32, #sparse1>
    bufferization.dealloc_tensor %1 : tensor<6x2x3xf32, #sparse>
    bufferization.dealloc_tensor %2 : tensor<2x3x6xf32, #sparse>
    bufferization.dealloc_tensor %3 : tensor<?x?x?xf32>
    bufferization.dealloc_tensor %4 : tensor<?x?x?xf32>
    bufferization.dealloc_tensor %5 : tensor<?x?x?xf32>
    bufferization.dealloc_tensor %6 : tensor<?x?x?xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
#sparse = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : compressed(nonunique), d1 : singleton(nonunique), d2 : singleton), posWidth = 32, crdWidth = 32 }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton), posWidth = 32, crdWidth = 32 }>
"builtin.module"() ({
  "func.func"() <{arg_attrs = [{bufferization.access = "read"}], function_type = (tensor<?x?x?xf32>) -> (), sym_name = "printMemref3dF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{arg_attrs = [{bufferization.access = "read"}], function_type = (tensor<?x?xf32>) -> (), sym_name = "printMemref2dF32", sym_visibility = "private"}> ({
  }) {llvm.emit_c_interface} : () -> ()
  "func.func"() <{function_type = (tensor<5x6xf32>, tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32>, sym_name = "test_sparse_rhs"}> ({
  ^bb0(%arg21: tensor<5x6xf32>, %arg22: tensor<6x2x3xf32, #sparse>):
    %38 = "tensor.collapse_shape"(%arg22) <{reassociation = [[0], [1, 2]]}> : (tensor<6x2x3xf32, #sparse>) -> tensor<6x6xf32, #sparse1>
    %39 = "tensor.empty"() : () -> tensor<5x6xf32>
    %40 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %41 = "linalg.fill"(%40, %39) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32):
      "linalg.yield"(%arg26) : (f32) -> ()
    }) : (f32, tensor<5x6xf32>) -> tensor<5x6xf32>
    %42 = "linalg.matmul"(%arg21, %38, %41) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg23: f32, %arg24: f32, %arg25: f32):
      %45 = "arith.mulf"(%arg23, %arg24) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %46 = "arith.addf"(%arg25, %45) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%46) : (f32) -> ()
    }) : (tensor<5x6xf32>, tensor<6x6xf32, #sparse1>, tensor<5x6xf32>) -> tensor<5x6xf32>
    %43 = "tensor.expand_shape"(%42) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 5, 2, 3>}> : (tensor<5x6xf32>) -> tensor<5x2x3xf32>
    %44 = "tensor.cast"(%43) : (tensor<5x2x3xf32>) -> tensor<?x?x?xf32>
    "bufferization.dealloc_tensor"(%38) : (tensor<6x6xf32, #sparse1>) -> ()
    "func.return"(%44) : (tensor<?x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<5x6xf32, #sparse1>, tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32>, sym_name = "test_sparse_all"}> ({
  ^bb0(%arg14: tensor<5x6xf32, #sparse1>, %arg15: tensor<6x2x3xf32, #sparse>):
    %29 = "tensor.collapse_shape"(%arg15) <{reassociation = [[0], [1, 2]]}> : (tensor<6x2x3xf32, #sparse>) -> tensor<6x6xf32, #sparse1>
    %30 = "tensor.empty"() : () -> tensor<5x6xf32>
    %31 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %32 = "linalg.fill"(%31, %30) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg19: f32, %arg20: f32):
      "linalg.yield"(%arg19) : (f32) -> ()
    }) : (f32, tensor<5x6xf32>) -> tensor<5x6xf32>
    %33 = "linalg.matmul"(%arg14, %29, %32) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32, %arg18: f32):
      %36 = "arith.mulf"(%arg16, %arg17) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %37 = "arith.addf"(%arg18, %36) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%37) : (f32) -> ()
    }) : (tensor<5x6xf32, #sparse1>, tensor<6x6xf32, #sparse1>, tensor<5x6xf32>) -> tensor<5x6xf32>
    %34 = "tensor.expand_shape"(%33) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 5, 2, 3>}> : (tensor<5x6xf32>) -> tensor<5x2x3xf32>
    %35 = "tensor.cast"(%34) : (tensor<5x2x3xf32>) -> tensor<?x?x?xf32>
    "bufferization.dealloc_tensor"(%29) : (tensor<6x6xf32, #sparse1>) -> ()
    "func.return"(%35) : (tensor<?x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<5x6xf32>, tensor<6x2x3xf32>) -> tensor<?x?x?xf32>, sym_name = "test_dense"}> ({
  ^bb0(%arg7: tensor<5x6xf32>, %arg8: tensor<6x2x3xf32>):
    %20 = "tensor.collapse_shape"(%arg8) <{reassociation = [[0], [1, 2]]}> : (tensor<6x2x3xf32>) -> tensor<6x6xf32>
    %21 = "tensor.empty"() : () -> tensor<5x6xf32>
    %22 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %23 = "linalg.fill"(%22, %21) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg12: f32, %arg13: f32):
      "linalg.yield"(%arg12) : (f32) -> ()
    }) : (f32, tensor<5x6xf32>) -> tensor<5x6xf32>
    %24 = "linalg.matmul"(%arg7, %20, %23) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg9: f32, %arg10: f32, %arg11: f32):
      %27 = "arith.mulf"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %28 = "arith.addf"(%arg11, %27) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%28) : (f32) -> ()
    }) : (tensor<5x6xf32>, tensor<6x6xf32>, tensor<5x6xf32>) -> tensor<5x6xf32>
    %25 = "tensor.expand_shape"(%24) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 5, 2, 3>}> : (tensor<5x6xf32>) -> tensor<5x2x3xf32>
    %26 = "tensor.cast"(%25) : (tensor<5x2x3xf32>) -> tensor<?x?x?xf32>
    "func.return"(%26) : (tensor<?x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<5x6xf32, #sparse1>, tensor<2x3x6xf32, #sparse>) -> tensor<?x?x?xf32>, sym_name = "test_sparse_all_2"}> ({
  ^bb0(%arg0: tensor<5x6xf32, #sparse1>, %arg1: tensor<2x3x6xf32, #sparse>):
    %11 = "tensor.collapse_shape"(%arg1) <{reassociation = [[0, 1], [2]]}> : (tensor<2x3x6xf32, #sparse>) -> tensor<6x6xf32, #sparse1>
    %12 = "tensor.empty"() : () -> tensor<5x6xf32>
    %13 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %14 = "linalg.fill"(%13, %12) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<5x6xf32>) -> tensor<5x6xf32>
    %15 = "linalg.matmul"(%arg0, %11, %14) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %18 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %19 = "arith.addf"(%arg4, %18) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%19) : (f32) -> ()
    }) : (tensor<5x6xf32, #sparse1>, tensor<6x6xf32, #sparse1>, tensor<5x6xf32>) -> tensor<5x6xf32>
    %16 = "tensor.expand_shape"(%15) <{reassociation = [[0], [1, 2]], static_output_shape = array<i64: 5, 2, 3>}> : (tensor<5x6xf32>) -> tensor<5x2x3xf32>
    %17 = "tensor.cast"(%16) : (tensor<5x2x3xf32>) -> tensor<?x?x?xf32>
    "bufferization.dealloc_tensor"(%11) : (tensor<6x6xf32, #sparse1>) -> ()
    "func.return"(%17) : (tensor<?x?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = sparse<[[0, 0], [1, 1], [2, 2], [2, 3], [4, 5]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00]> : tensor<5x6xf32>}> : () -> tensor<5x6xf32>
    %1 = "arith.constant"() <{value = sparse<[[0, 0, 0], [1, 1, 1], [2, 1, 1]], [6.000000e+00, 7.000000e+00, 8.000000e+00]> : tensor<6x2x3xf32>}> : () -> tensor<6x2x3xf32>
    %2 = "arith.constant"() <{value = dense<[2, 3, 6]> : tensor<3xi32>}> : () -> tensor<3xi32>
    %3 = "tensor.reshape"(%1, %2) : (tensor<6x2x3xf32>, tensor<3xi32>) -> tensor<2x3x6xf32>
    %4 = "sparse_tensor.convert"(%0) : (tensor<5x6xf32>) -> tensor<5x6xf32, #sparse1>
    %5 = "sparse_tensor.convert"(%1) : (tensor<6x2x3xf32>) -> tensor<6x2x3xf32, #sparse>
    %6 = "sparse_tensor.convert"(%3) : (tensor<2x3x6xf32>) -> tensor<2x3x6xf32, #sparse>
    %7 = "func.call"(%0, %1) <{callee = @test_dense}> : (tensor<5x6xf32>, tensor<6x2x3xf32>) -> tensor<?x?x?xf32>
    "func.call"(%7) <{callee = @printMemref3dF32}> : (tensor<?x?x?xf32>) -> ()
    %8 = "func.call"(%0, %5) <{callee = @test_sparse_rhs}> : (tensor<5x6xf32>, tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32>
    "func.call"(%8) <{callee = @printMemref3dF32}> : (tensor<?x?x?xf32>) -> ()
    %9 = "func.call"(%4, %5) <{callee = @test_sparse_all}> : (tensor<5x6xf32, #sparse1>, tensor<6x2x3xf32, #sparse>) -> tensor<?x?x?xf32>
    "func.call"(%9) <{callee = @printMemref3dF32}> : (tensor<?x?x?xf32>) -> ()
    %10 = "func.call"(%4, %6) <{callee = @test_sparse_all_2}> : (tensor<5x6xf32, #sparse1>, tensor<2x3x6xf32, #sparse>) -> tensor<?x?x?xf32>
    "func.call"(%9) <{callee = @printMemref3dF32}> : (tensor<?x?x?xf32>) -> ()
    "bufferization.dealloc_tensor"(%4) : (tensor<5x6xf32, #sparse1>) -> ()
    "bufferization.dealloc_tensor"(%5) : (tensor<6x2x3xf32, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%6) : (tensor<2x3x6xf32, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%7) : (tensor<?x?x?xf32>) -> ()
    "bufferization.dealloc_tensor"(%8) : (tensor<?x?x?xf32>) -> ()
    "bufferization.dealloc_tensor"(%9) : (tensor<?x?x?xf32>) -> ()
    "bufferization.dealloc_tensor"(%10) : (tensor<?x?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_7 {
            input: r#"//--------------------------------------------------------------------------------------------------
// WHEN CREATING A NEW TEST, PLEASE JUST COPY & PASTE WITHOUT EDITS.
//
// Set-up that's shared across all tests in this directory. In principle, this
// config could be moved to lit.local.cfg. However, there are downstream users that
//  do not use these LIT config files. Hence why this is kept inline.
//
// DEFINE: %{sparsifier_opts} = enable-runtime-library=true
// DEFINE: %{sparsifier_opts_sve} = enable-arm-sve=true %{sparsifier_opts}
// DEFINE: %{compile} = mlir-opt %s --sparsifier="%{sparsifier_opts}"
// DEFINE: %{compile_sve} = mlir-opt %s --sparsifier="%{sparsifier_opts_sve}"
// DEFINE: %{run_libs} = -shared-libs=%mlir_c_runner_utils,%mlir_runner_utils
// DEFINE: %{run_libs_sve} = -shared-libs=%native_mlir_runner_utils,%native_mlir_c_runner_utils
// DEFINE: %{run_opts} = -e main -entry-point-result=void
// DEFINE: %{run} = mlir-runner %{run_opts} %{run_libs}
// DEFINE: %{run_sve} = %mcr_aarch64_cmd --march=aarch64 --mattr="+sve" %{run_opts} %{run_libs_sve}
//
// DEFINE: %{env} =
//--------------------------------------------------------------------------------------------------

//
// Do the same run, but now with direct IR generation.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false enable-buffer-initialization=true
//
// Do the same run, but now with vectorization.
// REDEFINE: %{sparsifier_opts} = enable-runtime-library=false enable-buffer-initialization=true vl=2 reassociate-fp-reductions=true enable-index-optimizations=true
//
// Do the same run, but now with  VLA vectorization.

#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
#DenseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : dense)}>

//
// Traits for 1-d tensor (aka vector) operations.
//
#trait_scale = {
  indexing_maps = [
    affine_map<(i) -> (i)>,  // a (in)
    affine_map<(i) -> (i)>   // x (out)
  ],
  iterator_types = ["parallel"],
  doc = "x(i) = a(i) * 2.0"
}
#trait_scale_inpl = {
  indexing_maps = [
    affine_map<(i) -> (i)>   // x (out)
  ],
  iterator_types = ["parallel"],
  doc = "x(i) *= 2.0"
}
#trait_op = {
  indexing_maps = [
    affine_map<(i) -> (i)>,  // a (in)
    affine_map<(i) -> (i)>,  // b (in)
    affine_map<(i) -> (i)>   // x (out)
  ],
  iterator_types = ["parallel"],
  doc = "x(i) = a(i) OP b(i)"
}
#trait_dot = {
  indexing_maps = [
    affine_map<(i) -> (i)>,  // a (in)
    affine_map<(i) -> (i)>,  // b (in)
    affine_map<(i) -> ()>   // x (out)
  ],
  iterator_types = ["parallel"],
  doc = "x(i) += a(i) * b(i)"
}

module {
  // Scales a sparse vector into a new sparse vector.
  func.func @vector_scale(%arga: tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector> {
    %s = arith.constant 2.0 : f64
    %c = arith.constant 0 : index
    %d = tensor.dim %arga, %c : tensor<?xf64, #SparseVector>
    %xv = tensor.empty(%d) : tensor<?xf64, #SparseVector>
    %0 = linalg.generic #trait_scale
       ins(%arga: tensor<?xf64, #SparseVector>)
        outs(%xv: tensor<?xf64, #SparseVector>) {
        ^bb(%a: f64, %x: f64):
          %1 = arith.mulf %a, %s : f64
          linalg.yield %1 : f64
    } -> tensor<?xf64, #SparseVector>
    return %0 : tensor<?xf64, #SparseVector>
  }

  // Scales a sparse vector in place.
  func.func @vector_scale_inplace(%argx: tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector> {
    %s = arith.constant 2.0 : f64
    %0 = linalg.generic #trait_scale_inpl
      outs(%argx: tensor<?xf64, #SparseVector>) {
        ^bb(%x: f64):
          %1 = arith.mulf %x, %s : f64
          linalg.yield %1 : f64
    } -> tensor<?xf64, #SparseVector>
    return %0 : tensor<?xf64, #SparseVector>
  }

  // Adds two sparse vectors into a new sparse vector.
  func.func @vector_add(%arga: tensor<?xf64, #SparseVector>,
                   %argb: tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector> {
    %c = arith.constant 0 : index
    %d = tensor.dim %arga, %c : tensor<?xf64, #SparseVector>
    %xv = tensor.empty(%d) : tensor<?xf64, #SparseVector>
    %0 = linalg.generic #trait_op
       ins(%arga, %argb: tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>)
        outs(%xv: tensor<?xf64, #SparseVector>) {
        ^bb(%a: f64, %b: f64, %x: f64):
          %1 = arith.addf %a, %b : f64
          linalg.yield %1 : f64
    } -> tensor<?xf64, #SparseVector>
    return %0 : tensor<?xf64, #SparseVector>
  }

  // Multiplies two sparse vectors into a new sparse vector.
  func.func @vector_mul(%arga: tensor<?xf64, #SparseVector>,
                   %argb: tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector> {
    %c = arith.constant 0 : index
    %d = tensor.dim %arga, %c : tensor<?xf64, #SparseVector>
    %xv = tensor.empty(%d) : tensor<?xf64, #SparseVector>
    %0 = linalg.generic #trait_op
       ins(%arga, %argb: tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>)
        outs(%xv: tensor<?xf64, #SparseVector>) {
        ^bb(%a: f64, %b: f64, %x: f64):
          %1 = arith.mulf %a, %b : f64
          linalg.yield %1 : f64
    } -> tensor<?xf64, #SparseVector>
    return %0 : tensor<?xf64, #SparseVector>
  }

  // Multiplies two sparse vectors into a new "annotated" dense vector.
  func.func @vector_mul_d(%arga: tensor<?xf64, #SparseVector>,
                     %argb: tensor<?xf64, #SparseVector>) -> tensor<?xf64, #DenseVector> {
    %c = arith.constant 0 : index
    %d = tensor.dim %arga, %c : tensor<?xf64, #SparseVector>
    %xv = tensor.empty(%d) : tensor<?xf64, #DenseVector>
    %0 = linalg.generic #trait_op
       ins(%arga, %argb: tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>)
        outs(%xv: tensor<?xf64, #DenseVector>) {
        ^bb(%a: f64, %b: f64, %x: f64):
          %1 = arith.mulf %a, %b : f64
          linalg.yield %1 : f64
    } -> tensor<?xf64, #DenseVector>
    return %0 : tensor<?xf64, #DenseVector>
  }

  // Sum reduces dot product of two sparse vectors.
  func.func @vector_dotprod(%arga: tensor<?xf64, #SparseVector>,
                       %argb: tensor<?xf64, #SparseVector>,
                       %argx: tensor<f64>) -> tensor<f64> {
    %0 = linalg.generic #trait_dot
       ins(%arga, %argb: tensor<?xf64, #SparseVector>, tensor<?xf64, #SparseVector>)
        outs(%argx: tensor<f64>) {
        ^bb(%a: f64, %b: f64, %x: f64):
          %1 = arith.mulf %a, %b : f64
          %2 = arith.addf %x, %1 : f64
          linalg.yield %2 : f64
    } -> tensor<f64>
    return %0 : tensor<f64>
  }

  // Driver method to call and verify vector kernels.
  func.func @main() {
    %c0 = arith.constant 0 : index
    %d1 = arith.constant 1.1 : f64

    // Setup sparse vectors.
    %v1 = arith.constant sparse<
       [ [0], [3], [11], [17], [20], [21], [28], [29], [31] ],
         [ 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0 ]
    > : tensor<32xf64>
    %v2 = arith.constant sparse<
       [ [1], [3], [4], [10], [16], [18], [21], [28], [29], [31] ],
         [11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0 ]
    > : tensor<32xf64>
    %sv1 = sparse_tensor.convert %v1 : tensor<32xf64> to tensor<?xf64, #SparseVector>
    // TODO: Use %sv1 when copying sparse tensors is supported.
    %sv1_dup = sparse_tensor.convert %v1 : tensor<32xf64> to tensor<?xf64, #SparseVector>
    %sv2 = sparse_tensor.convert %v2 : tensor<32xf64> to tensor<?xf64, #SparseVector>

    // Setup memory for a single reduction scalar.
    %x = tensor.from_elements %d1 : tensor<f64>

    // Call sparse vector kernels.
    %0 = call @vector_scale(%sv1)
       : (tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector>
    %1 = call @vector_scale_inplace(%sv1_dup)
       : (tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector>
    %2 = call @vector_add(%1, %sv2)
       : (tensor<?xf64, #SparseVector>,
          tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector>
    %3 = call @vector_mul(%1, %sv2)
       : (tensor<?xf64, #SparseVector>,
          tensor<?xf64, #SparseVector>) -> tensor<?xf64, #SparseVector>
    %4 = call @vector_mul_d(%1, %sv2)
       : (tensor<?xf64, #SparseVector>,
          tensor<?xf64, #SparseVector>) -> tensor<?xf64, #DenseVector>
    %5 = call @vector_dotprod(%1, %sv2, %x)
       : (tensor<?xf64, #SparseVector>,
          tensor<?xf64, #SparseVector>, tensor<f64>) -> tensor<f64>

    //
    // Verify the results.
    //
    //
    sparse_tensor.print %sv1 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %sv2 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %0 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %1 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %2 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %3 : tensor<?xf64, #SparseVector>
    sparse_tensor.print %4 : tensor<?xf64, #DenseVector>
    %v5 = tensor.extract %5[] : tensor<f64>
    vector.print %v5 : f64

    // Release the resources.
    bufferization.dealloc_tensor %sv1 : tensor<?xf64, #SparseVector>
    bufferization.dealloc_tensor %sv1_dup : tensor<?xf64, #SparseVector>
    bufferization.dealloc_tensor %sv2 : tensor<?xf64, #SparseVector>
    bufferization.dealloc_tensor %0 : tensor<?xf64, #SparseVector>
    // Note: No dealloc for %1 because it was inplace!
    bufferization.dealloc_tensor %2 : tensor<?xf64, #SparseVector>
    bufferization.dealloc_tensor %3 : tensor<?xf64, #SparseVector>
    bufferization.dealloc_tensor %4 : tensor<?xf64, #DenseVector>
    bufferization.dealloc_tensor %5 : tensor<f64>
    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> ()>
#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>
module {
  func.func @vector_scale(%arg0: tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse> {
    %cst = arith.constant 2.000000e+00 : f64
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xf64, #sparse>
    %0 = tensor.empty(%dim) : tensor<?xf64, #sparse>
    %1 = linalg.generic {doc = "x(i) = a(i) * 2.0", indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg0 : tensor<?xf64, #sparse>) outs(%0 : tensor<?xf64, #sparse>) {
    ^bb0(%in: f64, %out: f64):
      %2 = arith.mulf %in, %cst : f64
      linalg.yield %2 : f64
    } -> tensor<?xf64, #sparse>
    return %1 : tensor<?xf64, #sparse>
  }
  func.func @vector_scale_inplace(%arg0: tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse> {
    %cst = arith.constant 2.000000e+00 : f64
    %0 = linalg.generic {doc = "x(i) *= 2.0", indexing_maps = [#map], iterator_types = ["parallel"]} outs(%arg0 : tensor<?xf64, #sparse>) {
    ^bb0(%out: f64):
      %1 = arith.mulf %out, %cst : f64
      linalg.yield %1 : f64
    } -> tensor<?xf64, #sparse>
    return %0 : tensor<?xf64, #sparse>
  }
  func.func @vector_add(%arg0: tensor<?xf64, #sparse>, %arg1: tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse> {
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xf64, #sparse>
    %0 = tensor.empty(%dim) : tensor<?xf64, #sparse>
    %1 = linalg.generic {doc = "x(i) = a(i) OP b(i)", indexing_maps = [#map, #map, #map], iterator_types = ["parallel"]} ins(%arg0, %arg1 : tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) outs(%0 : tensor<?xf64, #sparse>) {
    ^bb0(%in: f64, %in_0: f64, %out: f64):
      %2 = arith.addf %in, %in_0 : f64
      linalg.yield %2 : f64
    } -> tensor<?xf64, #sparse>
    return %1 : tensor<?xf64, #sparse>
  }
  func.func @vector_mul(%arg0: tensor<?xf64, #sparse>, %arg1: tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse> {
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xf64, #sparse>
    %0 = tensor.empty(%dim) : tensor<?xf64, #sparse>
    %1 = linalg.generic {doc = "x(i) = a(i) OP b(i)", indexing_maps = [#map, #map, #map], iterator_types = ["parallel"]} ins(%arg0, %arg1 : tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) outs(%0 : tensor<?xf64, #sparse>) {
    ^bb0(%in: f64, %in_0: f64, %out: f64):
      %2 = arith.mulf %in, %in_0 : f64
      linalg.yield %2 : f64
    } -> tensor<?xf64, #sparse>
    return %1 : tensor<?xf64, #sparse>
  }
  func.func @vector_mul_d(%arg0: tensor<?xf64, #sparse>, %arg1: tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse1> {
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xf64, #sparse>
    %0 = tensor.empty(%dim) : tensor<?xf64, #sparse1>
    %1 = linalg.generic {doc = "x(i) = a(i) OP b(i)", indexing_maps = [#map, #map, #map], iterator_types = ["parallel"]} ins(%arg0, %arg1 : tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) outs(%0 : tensor<?xf64, #sparse1>) {
    ^bb0(%in: f64, %in_0: f64, %out: f64):
      %2 = arith.mulf %in, %in_0 : f64
      linalg.yield %2 : f64
    } -> tensor<?xf64, #sparse1>
    return %1 : tensor<?xf64, #sparse1>
  }
  func.func @vector_dotprod(%arg0: tensor<?xf64, #sparse>, %arg1: tensor<?xf64, #sparse>, %arg2: tensor<f64>) -> tensor<f64> {
    %0 = linalg.generic {doc = "x(i) += a(i) * b(i)", indexing_maps = [#map, #map, #map1], iterator_types = ["parallel"]} ins(%arg0, %arg1 : tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) outs(%arg2 : tensor<f64>) {
    ^bb0(%in: f64, %in_0: f64, %out: f64):
      %1 = arith.mulf %in, %in_0 : f64
      %2 = arith.addf %out, %1 : f64
      linalg.yield %2 : f64
    } -> tensor<f64>
    return %0 : tensor<f64>
  }
  func.func @main() {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 1.100000e+00 : f64
    %cst_0 = arith.constant sparse<[[0], [3], [11], [17], [20], [21], [28], [29], [31]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00]> : tensor<32xf64>
    %cst_1 = arith.constant sparse<[[1], [3], [4], [10], [16], [18], [21], [28], [29], [31]], [1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01, 1.700000e+01, 1.800000e+01, 1.900000e+01, 2.000000e+01]> : tensor<32xf64>
    %0 = sparse_tensor.convert %cst_0 : tensor<32xf64> to tensor<?xf64, #sparse>
    %1 = sparse_tensor.convert %cst_0 : tensor<32xf64> to tensor<?xf64, #sparse>
    %2 = sparse_tensor.convert %cst_1 : tensor<32xf64> to tensor<?xf64, #sparse>
    %from_elements = tensor.from_elements %cst : tensor<f64>
    %3 = call @vector_scale(%0) : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %4 = call @vector_scale_inplace(%1) : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %5 = call @vector_add(%4, %2) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %6 = call @vector_mul(%4, %2) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %7 = call @vector_mul_d(%4, %2) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse1>
    %8 = call @vector_dotprod(%4, %2, %from_elements) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>, tensor<f64>) -> tensor<f64>
    sparse_tensor.print %0 : tensor<?xf64, #sparse>
    sparse_tensor.print %2 : tensor<?xf64, #sparse>
    sparse_tensor.print %3 : tensor<?xf64, #sparse>
    sparse_tensor.print %4 : tensor<?xf64, #sparse>
    sparse_tensor.print %5 : tensor<?xf64, #sparse>
    sparse_tensor.print %6 : tensor<?xf64, #sparse>
    sparse_tensor.print %7 : tensor<?xf64, #sparse1>
    %extracted = tensor.extract %8[] : tensor<f64>
    vector.print %extracted : f64
    bufferization.dealloc_tensor %0 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %1 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %2 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %3 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %5 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %6 : tensor<?xf64, #sparse>
    bufferization.dealloc_tensor %7 : tensor<?xf64, #sparse1>
    bufferization.dealloc_tensor %8 : tensor<f64>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> ()>
#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>, sym_name = "vector_scale"}> ({
  ^bb0(%arg23: tensor<?xf64, #sparse>):
    %36 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %37 = "arith.constant"() <{value = 0 : index}> : () -> index
    %38 = "tensor.dim"(%arg23, %37) : (tensor<?xf64, #sparse>, index) -> index
    %39 = "tensor.empty"(%38) : (index) -> tensor<?xf64, #sparse>
    %40 = "linalg.generic"(%arg23, %39) <{doc = "x(i) = a(i) * 2.0", indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg24: f64, %arg25: f64):
      %41 = "arith.mulf"(%arg24, %36) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%41) : (f64) -> ()
    }) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    "func.return"(%40) : (tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>, sym_name = "vector_scale_inplace"}> ({
  ^bb0(%arg21: tensor<?xf64, #sparse>):
    %33 = "arith.constant"() <{value = 2.000000e+00 : f64}> : () -> f64
    %34 = "linalg.generic"(%arg21) <{doc = "x(i) *= 2.0", indexing_maps = [#map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg22: f64):
      %35 = "arith.mulf"(%arg22, %33) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%35) : (f64) -> ()
    }) : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    "func.return"(%34) : (tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>, sym_name = "vector_add"}> ({
  ^bb0(%arg16: tensor<?xf64, #sparse>, %arg17: tensor<?xf64, #sparse>):
    %28 = "arith.constant"() <{value = 0 : index}> : () -> index
    %29 = "tensor.dim"(%arg16, %28) : (tensor<?xf64, #sparse>, index) -> index
    %30 = "tensor.empty"(%29) : (index) -> tensor<?xf64, #sparse>
    %31 = "linalg.generic"(%arg16, %arg17, %30) <{doc = "x(i) = a(i) OP b(i)", indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg18: f64, %arg19: f64, %arg20: f64):
      %32 = "arith.addf"(%arg18, %arg19) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%32) : (f64) -> ()
    }) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    "func.return"(%31) : (tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>, sym_name = "vector_mul"}> ({
  ^bb0(%arg11: tensor<?xf64, #sparse>, %arg12: tensor<?xf64, #sparse>):
    %23 = "arith.constant"() <{value = 0 : index}> : () -> index
    %24 = "tensor.dim"(%arg11, %23) : (tensor<?xf64, #sparse>, index) -> index
    %25 = "tensor.empty"(%24) : (index) -> tensor<?xf64, #sparse>
    %26 = "linalg.generic"(%arg11, %arg12, %25) <{doc = "x(i) = a(i) OP b(i)", indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg13: f64, %arg14: f64, %arg15: f64):
      %27 = "arith.mulf"(%arg13, %arg14) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%27) : (f64) -> ()
    }) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    "func.return"(%26) : (tensor<?xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse1>, sym_name = "vector_mul_d"}> ({
  ^bb0(%arg6: tensor<?xf64, #sparse>, %arg7: tensor<?xf64, #sparse>):
    %18 = "arith.constant"() <{value = 0 : index}> : () -> index
    %19 = "tensor.dim"(%arg6, %18) : (tensor<?xf64, #sparse>, index) -> index
    %20 = "tensor.empty"(%19) : (index) -> tensor<?xf64, #sparse1>
    %21 = "linalg.generic"(%arg6, %arg7, %20) <{doc = "x(i) = a(i) OP b(i)", indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg8: f64, %arg9: f64, %arg10: f64):
      %22 = "arith.mulf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%22) : (f64) -> ()
    }) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>, tensor<?xf64, #sparse1>) -> tensor<?xf64, #sparse1>
    "func.return"(%21) : (tensor<?xf64, #sparse1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>, tensor<f64>) -> tensor<f64>, sym_name = "vector_dotprod"}> ({
  ^bb0(%arg0: tensor<?xf64, #sparse>, %arg1: tensor<?xf64, #sparse>, %arg2: tensor<f64>):
    %15 = "linalg.generic"(%arg0, %arg1, %arg2) <{doc = "x(i) += a(i) * b(i)", indexing_maps = [#map, #map, #map1], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg3: f64, %arg4: f64, %arg5: f64):
      %16 = "arith.mulf"(%arg3, %arg4) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      %17 = "arith.addf"(%arg5, %16) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "linalg.yield"(%17) : (f64) -> ()
    }) : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>, tensor<f64>) -> tensor<f64>
    "func.return"(%15) : (tensor<f64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1.100000e+00 : f64}> : () -> f64
    %2 = "arith.constant"() <{value = sparse<[[0], [3], [11], [17], [20], [21], [28], [29], [31]], [1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00]> : tensor<32xf64>}> : () -> tensor<32xf64>
    %3 = "arith.constant"() <{value = sparse<[[1], [3], [4], [10], [16], [18], [21], [28], [29], [31]], [1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01, 1.700000e+01, 1.800000e+01, 1.900000e+01, 2.000000e+01]> : tensor<32xf64>}> : () -> tensor<32xf64>
    %4 = "sparse_tensor.convert"(%2) : (tensor<32xf64>) -> tensor<?xf64, #sparse>
    %5 = "sparse_tensor.convert"(%2) : (tensor<32xf64>) -> tensor<?xf64, #sparse>
    %6 = "sparse_tensor.convert"(%3) : (tensor<32xf64>) -> tensor<?xf64, #sparse>
    %7 = "tensor.from_elements"(%1) : (f64) -> tensor<f64>
    %8 = "func.call"(%4) <{callee = @vector_scale}> : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %9 = "func.call"(%5) <{callee = @vector_scale_inplace}> : (tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %10 = "func.call"(%9, %6) <{callee = @vector_add}> : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %11 = "func.call"(%9, %6) <{callee = @vector_mul}> : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse>
    %12 = "func.call"(%9, %6) <{callee = @vector_mul_d}> : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>) -> tensor<?xf64, #sparse1>
    %13 = "func.call"(%9, %6, %7) <{callee = @vector_dotprod}> : (tensor<?xf64, #sparse>, tensor<?xf64, #sparse>, tensor<f64>) -> tensor<f64>
    "sparse_tensor.print"(%4) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%6) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%8) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%9) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%10) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%11) : (tensor<?xf64, #sparse>) -> ()
    "sparse_tensor.print"(%12) : (tensor<?xf64, #sparse1>) -> ()
    %14 = "tensor.extract"(%13) : (tensor<f64>) -> f64
    "vector.print"(%14) <{punctuation = #vector.punctuation<newline>}> : (f64) -> ()
    "bufferization.dealloc_tensor"(%4) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%5) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%6) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%8) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%10) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%11) : (tensor<?xf64, #sparse>) -> ()
    "bufferization.dealloc_tensor"(%12) : (tensor<?xf64, #sparse1>) -> ()
    "bufferization.dealloc_tensor"(%13) : (tensor<f64>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_8 {
            input: r#"func.func @main() {
  %c5x = arith.constant dense<0.0> : tensor<5xf32>
  %c4x = arith.constant dense<0.0> : tensor<4xf32>
  %d5x = tensor.cast %c5x : tensor<5xf32> to tensor<?xf32>
  %d4x = tensor.cast %c4x : tensor<4xf32> to tensor<?xf32>

  func.call @simple_add(%d5x, %d4x) : (tensor<?xf32>, tensor<?xf32>) -> (tensor<?xf32>)

  func.call @simple_add(%d4x, %d5x) : (tensor<?xf32>, tensor<?xf32>) -> (tensor<?xf32>)

  %c1x1 = arith.constant dense<0.0> : tensor<1x1xf32>
  %c1x4 = arith.constant dense<0.0> : tensor<1x4xf32>
  %c4x4 = arith.constant dense<0.0> : tensor<4x4xf32>
  %c4x5 = arith.constant dense<0.0> : tensor<4x5xf32>
  %c5x4 = arith.constant dense<0.0> : tensor<5x4xf32>
  %d1x1 = tensor.cast %c1x1 : tensor<1x1xf32> to tensor<?x?xf32>
  %d1x4 = tensor.cast %c1x4 : tensor<1x4xf32> to tensor<?x?xf32>
  %d4x4 = tensor.cast %c4x4 : tensor<4x4xf32> to tensor<?x?xf32>
  %d4x5 = tensor.cast %c4x5 : tensor<4x5xf32> to tensor<?x?xf32>
  %d5x4 = tensor.cast %c5x4 : tensor<5x4xf32> to tensor<?x?xf32>


  func.call @broadcast_add(%d1x4, %d4x5) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)



  func.call @broadcast_add(%d5x4, %d4x5) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  func.call @matmul_generic(%d4x5, %d4x5) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  func.call @matmul_named(%d4x5, %d4x5) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  %c64x57 = arith.constant dense<0.0> : tensor<16x29xf32>
  %c3x4 = arith.constant dense<0.0> : tensor<3x4xf32>

  func.call @reverse_from_3(%d5x) : (tensor<?xf32>) -> (tensor<?xf32>)

  %c0x = arith.constant dense<1.0> : tensor<0xf32>
  %d0x = tensor.cast %c0x : tensor<0xf32> to tensor<?xf32>

  %c0x5 = arith.constant dense<0.0> : tensor<0x5xf32>
  %d0x5 = tensor.cast %c0x5 : tensor<0x5xf32> to tensor<?x?xf32>

  func.call @fill_empty_1d(%d0x) : (tensor<?xf32>) -> (tensor<?xf32>)

  func.call @simple_add(%d5x, %d5x) : (tensor<?xf32>, tensor<?xf32>) -> (tensor<?xf32>)

  func.call @fill_empty_2d(%d0x5) : (tensor<?x?xf32>) -> (tensor<?x?xf32>)

  func.call @conv(%c64x57, %c3x4) : (tensor<16x29xf32>, tensor<3x4xf32>) -> (tensor<5x7xf32>)

  func.call @reverse_from_3(%d4x) : (tensor<?xf32>) -> (tensor<?xf32>)

  func.call @matmul_named(%d5x4, %d4x5) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  func.call @matmul_generic(%d5x4, %d4x5) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  func.call @broadcast_add(%d1x1, %d1x1) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  func.call @broadcast_add(%d1x1, %d4x5) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  func.call @broadcast_add(%d4x4, %d1x4) : (tensor<?x?xf32>, tensor<?x?xf32>) -> (tensor<?x?xf32>)

  return
}


#identity1D = affine_map<(d0) -> (d0)>

func.func @simple_add(%arg0: tensor<?xf32>, %arg1: tensor<?xf32>) -> (tensor<?xf32>) {
    %0 = linalg.generic {
      indexing_maps = [#identity1D, #identity1D],
      iterator_types = ["parallel"]
    } ins(%arg0 : tensor<?xf32>)
      outs(%arg1 : tensor<?xf32>) {
      ^bb0(%gen_arg1: f32, %gen_arg2: f32) :
        %tmp1 = arith.addf %gen_arg1, %gen_arg2 : f32
        linalg.yield %tmp1 : f32
    } -> tensor<?xf32>
    return %0 : tensor<?xf32>
}

#broadcastD0 = affine_map<(d0, d1) -> (0, d1)>
#broadcastD1 = affine_map<(d0, d1) -> (d0, 0)>
#identity2D = affine_map<(d0, d1) -> (d0, d1)>

func.func @broadcast_add(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
 // Calculate maximum dimension 0
  %c0 = arith.constant 0 : index
  %dim = tensor.dim %arg0, %c0 : tensor<?x?xf32>
  %dim_0 = tensor.dim %arg1, %c0 : tensor<?x?xf32>
  %0 = arith.maxui %dim, %dim_0 : index

  // Calculate maximum dimension 1
  %c1 = arith.constant 1 : index
  %dim_1 = tensor.dim %arg0, %c1 : tensor<?x?xf32>
  %dim_2 = tensor.dim %arg1, %c1 : tensor<?x?xf32>
  %1 = arith.maxui %dim_1, %dim_2 : index

  // Broadcast dimension 0 of %arg0
  %dim_3 = tensor.dim %arg0, %c0 : tensor<?x?xf32>
  %2 = arith.cmpi eq, %dim_3, %c1 : index
  %3 = scf.if %2 -> (tensor<?x?xf32>) {
    %dim_7 = tensor.dim %arg0, %c1 : tensor<?x?xf32>
    %12 = tensor.empty(%0, %dim_7) : tensor<?x?xf32>
    %13 = linalg.generic {
      indexing_maps = [#broadcastD0, #identity2D],
      iterator_types = ["parallel", "parallel"]
    } ins(%arg0 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<?x?xf32>
    scf.yield %13 : tensor<?x?xf32>
  } else {
    scf.yield %arg0 : tensor<?x?xf32>
  }

  // Broadcast dimension 1 of %arg0
  %dim_4 = tensor.dim %3, %c1 : tensor<?x?xf32>
  %4 = arith.cmpi eq, %dim_4, %c1 : index
  %5 = scf.if %4 -> (tensor<?x?xf32>) {
    %dim_7 = tensor.dim %3, %c0 : tensor<?x?xf32>
    %12 = tensor.empty(%dim_7, %1) : tensor<?x?xf32>
    %13 = linalg.generic {
      indexing_maps = [#broadcastD1, #identity2D],
      iterator_types = ["parallel", "parallel"]
    } ins(%3 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<?x?xf32>
    scf.yield %13 : tensor<?x?xf32>
  } else {
    scf.yield %3 : tensor<?x?xf32>
  }

  // Broadcast dimension 0 of %arg1
  %dim_5 = tensor.dim %arg1, %c0 : tensor<?x?xf32>
  %6 = arith.cmpi eq, %dim_5, %c1 : index
  %7 = scf.if %6 -> (tensor<?x?xf32>) {
    %dim_7 = tensor.dim %arg1, %c1 : tensor<?x?xf32>
    %12 = tensor.empty(%0, %dim_7) : tensor<?x?xf32>
    %13 = linalg.generic {
      indexing_maps = [#broadcastD0, #identity2D],
      iterator_types = ["parallel", "parallel"]
    } ins(%arg1 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<?x?xf32>
    scf.yield %13 : tensor<?x?xf32>
  } else {
    scf.yield %arg1 : tensor<?x?xf32>
  }

  // Broadcast dimension 1 of %arg1
  %dim_6 = tensor.dim %7, %c1 : tensor<?x?xf32>
  %8 = arith.cmpi eq, %dim_6, %c1 : index
  %9 = scf.if %8 -> (tensor<?x?xf32>) {
    %dim_7 = tensor.dim %7, %c0 : tensor<?x?xf32>
    %12 = tensor.empty(%dim_7, %1) : tensor<?x?xf32>
    %13 = linalg.generic {
      indexing_maps = [#broadcastD1, #identity2D],
      iterator_types = ["parallel", "parallel"]
    } ins(%7 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<?x?xf32>
    scf.yield %13 : tensor<?x?xf32>
  } else {
    scf.yield %7 : tensor<?x?xf32>
  }

  // Perform element-wise computation
  %10 = tensor.empty(%0, %1) : tensor<?x?xf32>
  %11 = linalg.generic {
    indexing_maps = [#identity2D, #identity2D, #identity2D],
    iterator_types = ["parallel", "parallel"]
  } ins(%5, %9 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%10 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_7: f32, %out: f32):
    %12 = arith.addf %in, %in_7 : f32
    linalg.yield %12 : f32
  } -> tensor<?x?xf32>
  return %11 : tensor<?x?xf32>
}

#matmul_accesses = [
  affine_map<(m, n, k) -> (m, k)>,
  affine_map<(m, n, k) -> (k, n)>,
  affine_map<(m, n, k) -> (m, n)>
]
#matmul_trait = {
  iterator_types = ["parallel", "parallel", "reduction"],
  indexing_maps = #matmul_accesses
}

func.func @matmul_generic(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %cf0 = arith.constant 0.0 : f32 
  %ci0 = arith.constant 0 : index 
  %ci1 = arith.constant 1 : index 
  %d0 = tensor.dim %arg0, %ci0 : tensor<?x?xf32>
  %d1 = tensor.dim %arg1, %ci1 : tensor<?x?xf32>
  %splat = tensor.splat %cf0[%d0, %d1] : tensor<?x?xf32>
  %0 = linalg.generic #matmul_trait ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%splat : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.mulf %in, %in_0 : f32
    %2 = arith.addf %out, %1 : f32
    linalg.yield %2 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @matmul_named(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %cf0 = arith.constant 0.0 : f32 
  %ci0 = arith.constant 0 : index 
  %ci1 = arith.constant 1 : index 
  %d0 = tensor.dim %arg0, %ci0 : tensor<?x?xf32>
  %d1 = tensor.dim %arg1, %ci1 : tensor<?x?xf32>
  %splat = tensor.splat %cf0[%d0, %d1] : tensor<?x?xf32>
  %0 = linalg.matmul  ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%splat : tensor<?x?xf32>) -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

#conv_trait = {
  indexing_maps = [affine_map<(d0, d1, d2, d3) -> (d0 * 3 + d2, d1 * 4 + d3)>, affine_map<(d0, d1, d2, d3) -> (d2, d3)>, affine_map<(d0, d1, d2, d3) -> (d0, d1)>],
  iterator_types = ["parallel", "parallel", "reduction", "reduction"]
}

func.func @conv(%arg0: tensor<16x29xf32>, %arg1: tensor<3x4xf32>) -> (tensor<5x7xf32>) {
  %c0 = arith.constant 0.0 : f32 
  %splat = tensor.splat %c0 : tensor<5x7xf32>
  %result = linalg.generic #conv_trait ins(%arg0, %arg1 : tensor<16x29xf32>, tensor<3x4xf32>) outs(%splat : tensor<5x7xf32>) {
  ^bb0(%in: f32, %in_64: f32, %out: f32):
    %5 = arith.mulf %in, %in_64 : f32
    %6 = arith.addf %out, %5 : f32
    linalg.yield %6 : f32
  } -> tensor<5x7xf32>
  return %result : tensor<5x7xf32>
}

#reverse_trait = {
  indexing_maps = [
          affine_map<(i) -> (3 - i)>,
          affine_map<(i) -> (i)>
  ],
  iterator_types = ["parallel"]
}

func.func @reverse_from_3(%arg0: tensor<?xf32>) -> (tensor<?xf32>) {
  %cf0 = arith.constant 0.0 : f32 
  %ci0 = arith.constant 0 : index 
  %d0 = tensor.dim %arg0, %ci0 : tensor<?xf32>
  %splat = tensor.splat %cf0[%d0] : tensor<?xf32>
  %result = linalg.generic #reverse_trait ins(%arg0: tensor<?xf32>) outs(%splat: tensor<?xf32>) {
    ^bb0(%a: f32, %b: f32):
    linalg.yield %a : f32
  } -> tensor<?xf32>
  return %result : tensor<?xf32>
}

func.func @fill_empty_1d(%arg0: tensor<?xf32>) -> (tensor<?xf32>) {
  %c0 = arith.constant 0.0 : f32
  %0 = linalg.fill ins(%c0 : f32) outs(%arg0 : tensor<?xf32>) -> tensor<?xf32>
  return %0 : tensor<?xf32>
}

func.func @fill_empty_2d(%arg0: tensor<?x?xf32>) -> (tensor<?x?xf32>) {
  %c0 = arith.constant 0.0 : f32
  %0 = linalg.fill ins(%c0 : f32) outs(%arg0 : tensor<?x?xf32>) -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0, d1) -> (0, d1)>
#map2 = affine_map<(d0, d1) -> (d0, d1)>
#map3 = affine_map<(d0, d1) -> (d0, 0)>
#map4 = affine_map<(d0, d1, d2) -> (d0, d2)>
#map5 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map6 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map7 = affine_map<(d0, d1, d2, d3) -> (d0 * 3 + d2, d1 * 4 + d3)>
#map8 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map9 = affine_map<(d0, d1, d2, d3) -> (d0, d1)>
#map10 = affine_map<(d0) -> (-d0 + 3)>
module {
  func.func @main() {
    %cst = arith.constant dense<0.000000e+00> : tensor<5xf32>
    %cst_0 = arith.constant dense<0.000000e+00> : tensor<4xf32>
    %cast = tensor.cast %cst : tensor<5xf32> to tensor<?xf32>
    %cast_1 = tensor.cast %cst_0 : tensor<4xf32> to tensor<?xf32>
    %0 = call @simple_add(%cast, %cast_1) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %1 = call @simple_add(%cast_1, %cast) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %cst_2 = arith.constant dense<0.000000e+00> : tensor<1x1xf32>
    %cst_3 = arith.constant dense<0.000000e+00> : tensor<1x4xf32>
    %cst_4 = arith.constant dense<0.000000e+00> : tensor<4x4xf32>
    %cst_5 = arith.constant dense<0.000000e+00> : tensor<4x5xf32>
    %cst_6 = arith.constant dense<0.000000e+00> : tensor<5x4xf32>
    %cast_7 = tensor.cast %cst_2 : tensor<1x1xf32> to tensor<?x?xf32>
    %cast_8 = tensor.cast %cst_3 : tensor<1x4xf32> to tensor<?x?xf32>
    %cast_9 = tensor.cast %cst_4 : tensor<4x4xf32> to tensor<?x?xf32>
    %cast_10 = tensor.cast %cst_5 : tensor<4x5xf32> to tensor<?x?xf32>
    %cast_11 = tensor.cast %cst_6 : tensor<5x4xf32> to tensor<?x?xf32>
    %2 = call @broadcast_add(%cast_8, %cast_10) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %3 = call @broadcast_add(%cast_11, %cast_10) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %4 = call @matmul_generic(%cast_10, %cast_10) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %5 = call @matmul_named(%cast_10, %cast_10) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %cst_12 = arith.constant dense<0.000000e+00> : tensor<16x29xf32>
    %cst_13 = arith.constant dense<0.000000e+00> : tensor<3x4xf32>
    %6 = call @reverse_from_3(%cast) : (tensor<?xf32>) -> tensor<?xf32>
    %cst_14 = arith.constant dense<1.000000e+00> : tensor<0xf32>
    %cast_15 = tensor.cast %cst_14 : tensor<0xf32> to tensor<?xf32>
    %cst_16 = arith.constant dense<0.000000e+00> : tensor<0x5xf32>
    %cast_17 = tensor.cast %cst_16 : tensor<0x5xf32> to tensor<?x?xf32>
    %7 = call @fill_empty_1d(%cast_15) : (tensor<?xf32>) -> tensor<?xf32>
    %8 = call @simple_add(%cast, %cast) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %9 = call @fill_empty_2d(%cast_17) : (tensor<?x?xf32>) -> tensor<?x?xf32>
    %10 = call @conv(%cst_12, %cst_13) : (tensor<16x29xf32>, tensor<3x4xf32>) -> tensor<5x7xf32>
    %11 = call @reverse_from_3(%cast_1) : (tensor<?xf32>) -> tensor<?xf32>
    %12 = call @matmul_named(%cast_11, %cast_10) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %13 = call @matmul_generic(%cast_11, %cast_10) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %14 = call @broadcast_add(%cast_7, %cast_7) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %15 = call @broadcast_add(%cast_7, %cast_10) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %16 = call @broadcast_add(%cast_9, %cast_8) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    return
  }
  func.func @simple_add(%arg0: tensor<?xf32>, %arg1: tensor<?xf32>) -> tensor<?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg0 : tensor<?xf32>) outs(%arg1 : tensor<?xf32>) {
    ^bb0(%in: f32, %out: f32):
      %1 = arith.addf %in, %out : f32
      linalg.yield %1 : f32
    } -> tensor<?xf32>
    return %0 : tensor<?xf32>
  }
  func.func @broadcast_add(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?x?xf32>
    %dim_0 = tensor.dim %arg1, %c0 : tensor<?x?xf32>
    %0 = arith.maxui %dim, %dim_0 : index
    %c1 = arith.constant 1 : index
    %dim_1 = tensor.dim %arg0, %c1 : tensor<?x?xf32>
    %dim_2 = tensor.dim %arg1, %c1 : tensor<?x?xf32>
    %1 = arith.maxui %dim_1, %dim_2 : index
    %dim_3 = tensor.dim %arg0, %c0 : tensor<?x?xf32>
    %2 = arith.cmpi eq, %dim_3, %c1 : index
    %3 = scf.if %2 -> (tensor<?x?xf32>) {
      %dim_7 = tensor.dim %arg0, %c1 : tensor<?x?xf32>
      %12 = tensor.empty(%0, %dim_7) : tensor<?x?xf32>
      %13 = linalg.generic {indexing_maps = [#map1, #map2], iterator_types = ["parallel", "parallel"]} ins(%arg0 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
      ^bb0(%in: f32, %out: f32):
        linalg.yield %in : f32
      } -> tensor<?x?xf32>
      scf.yield %13 : tensor<?x?xf32>
    } else {
      scf.yield %arg0 : tensor<?x?xf32>
    }
    %dim_4 = tensor.dim %3, %c1 : tensor<?x?xf32>
    %4 = arith.cmpi eq, %dim_4, %c1 : index
    %5 = scf.if %4 -> (tensor<?x?xf32>) {
      %dim_7 = tensor.dim %3, %c0 : tensor<?x?xf32>
      %12 = tensor.empty(%dim_7, %1) : tensor<?x?xf32>
      %13 = linalg.generic {indexing_maps = [#map3, #map2], iterator_types = ["parallel", "parallel"]} ins(%3 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
      ^bb0(%in: f32, %out: f32):
        linalg.yield %in : f32
      } -> tensor<?x?xf32>
      scf.yield %13 : tensor<?x?xf32>
    } else {
      scf.yield %3 : tensor<?x?xf32>
    }
    %dim_5 = tensor.dim %arg1, %c0 : tensor<?x?xf32>
    %6 = arith.cmpi eq, %dim_5, %c1 : index
    %7 = scf.if %6 -> (tensor<?x?xf32>) {
      %dim_7 = tensor.dim %arg1, %c1 : tensor<?x?xf32>
      %12 = tensor.empty(%0, %dim_7) : tensor<?x?xf32>
      %13 = linalg.generic {indexing_maps = [#map1, #map2], iterator_types = ["parallel", "parallel"]} ins(%arg1 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
      ^bb0(%in: f32, %out: f32):
        linalg.yield %in : f32
      } -> tensor<?x?xf32>
      scf.yield %13 : tensor<?x?xf32>
    } else {
      scf.yield %arg1 : tensor<?x?xf32>
    }
    %dim_6 = tensor.dim %7, %c1 : tensor<?x?xf32>
    %8 = arith.cmpi eq, %dim_6, %c1 : index
    %9 = scf.if %8 -> (tensor<?x?xf32>) {
      %dim_7 = tensor.dim %7, %c0 : tensor<?x?xf32>
      %12 = tensor.empty(%dim_7, %1) : tensor<?x?xf32>
      %13 = linalg.generic {indexing_maps = [#map3, #map2], iterator_types = ["parallel", "parallel"]} ins(%7 : tensor<?x?xf32>) outs(%12 : tensor<?x?xf32>) {
      ^bb0(%in: f32, %out: f32):
        linalg.yield %in : f32
      } -> tensor<?x?xf32>
      scf.yield %13 : tensor<?x?xf32>
    } else {
      scf.yield %7 : tensor<?x?xf32>
    }
    %10 = tensor.empty(%0, %1) : tensor<?x?xf32>
    %11 = linalg.generic {indexing_maps = [#map2, #map2, #map2], iterator_types = ["parallel", "parallel"]} ins(%5, %9 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%10 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_7: f32, %out: f32):
      %12 = arith.addf %in, %in_7 : f32
      linalg.yield %12 : f32
    } -> tensor<?x?xf32>
    return %11 : tensor<?x?xf32>
  }
  func.func @matmul_generic(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?x?xf32>
    %dim_0 = tensor.dim %arg1, %c1 : tensor<?x?xf32>
    %splat = tensor.splat %cst[%dim, %dim_0] : tensor<?x?xf32>
    %0 = linalg.generic {indexing_maps = [#map4, #map5, #map6], iterator_types = ["parallel", "parallel", "reduction"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%splat : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_1: f32, %out: f32):
      %1 = arith.mulf %in, %in_1 : f32
      %2 = arith.addf %out, %1 : f32
      linalg.yield %2 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @matmul_named(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?x?xf32>
    %dim_0 = tensor.dim %arg1, %c1 : tensor<?x?xf32>
    %splat = tensor.splat %cst[%dim, %dim_0] : tensor<?x?xf32>
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%splat : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @conv(%arg0: tensor<16x29xf32>, %arg1: tensor<3x4xf32>) -> tensor<5x7xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %splat = tensor.splat %cst : tensor<5x7xf32>
    %0 = linalg.generic {indexing_maps = [#map7, #map8, #map9], iterator_types = ["parallel", "parallel", "reduction", "reduction"]} ins(%arg0, %arg1 : tensor<16x29xf32>, tensor<3x4xf32>) outs(%splat : tensor<5x7xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.mulf %in, %in_0 : f32
      %2 = arith.addf %out, %1 : f32
      linalg.yield %2 : f32
    } -> tensor<5x7xf32>
    return %0 : tensor<5x7xf32>
  }
  func.func @reverse_from_3(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %dim = tensor.dim %arg0, %c0 : tensor<?xf32>
    %splat = tensor.splat %cst[%dim] : tensor<?xf32>
    %0 = linalg.generic {indexing_maps = [#map10, #map], iterator_types = ["parallel"]} ins(%arg0 : tensor<?xf32>) outs(%splat : tensor<?xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<?xf32>
    return %0 : tensor<?xf32>
  }
  func.func @fill_empty_1d(%arg0: tensor<?xf32>) -> tensor<?xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = linalg.fill ins(%cst : f32) outs(%arg0 : tensor<?xf32>) -> tensor<?xf32>
    return %0 : tensor<?xf32>
  }
  func.func @fill_empty_2d(%arg0: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = linalg.fill ins(%cst : f32) outs(%arg0 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0, d1) -> (0, d1)>
#map2 = affine_map<(d0, d1) -> (d0, d1)>
#map3 = affine_map<(d0, d1) -> (d0, 0)>
#map4 = affine_map<(d0, d1, d2) -> (d0, d2)>
#map5 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map6 = affine_map<(d0, d1, d2) -> (d0, d1)>
#map7 = affine_map<(d0, d1, d2, d3) -> (d0 * 3 + d2, d1 * 4 + d3)>
#map8 = affine_map<(d0, d1, d2, d3) -> (d2, d3)>
#map9 = affine_map<(d0, d1, d2, d3) -> (d0, d1)>
#map10 = affine_map<(d0) -> (-d0 + 3)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %69 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<5xf32>}> : () -> tensor<5xf32>
    %70 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<4xf32>}> : () -> tensor<4xf32>
    %71 = "tensor.cast"(%69) : (tensor<5xf32>) -> tensor<?xf32>
    %72 = "tensor.cast"(%70) : (tensor<4xf32>) -> tensor<?xf32>
    %73 = "func.call"(%71, %72) <{callee = @simple_add}> : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %74 = "func.call"(%72, %71) <{callee = @simple_add}> : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %75 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<1x1xf32>}> : () -> tensor<1x1xf32>
    %76 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<1x4xf32>}> : () -> tensor<1x4xf32>
    %77 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<4x4xf32>}> : () -> tensor<4x4xf32>
    %78 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<4x5xf32>}> : () -> tensor<4x5xf32>
    %79 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<5x4xf32>}> : () -> tensor<5x4xf32>
    %80 = "tensor.cast"(%75) : (tensor<1x1xf32>) -> tensor<?x?xf32>
    %81 = "tensor.cast"(%76) : (tensor<1x4xf32>) -> tensor<?x?xf32>
    %82 = "tensor.cast"(%77) : (tensor<4x4xf32>) -> tensor<?x?xf32>
    %83 = "tensor.cast"(%78) : (tensor<4x5xf32>) -> tensor<?x?xf32>
    %84 = "tensor.cast"(%79) : (tensor<5x4xf32>) -> tensor<?x?xf32>
    %85 = "func.call"(%81, %83) <{callee = @broadcast_add}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %86 = "func.call"(%84, %83) <{callee = @broadcast_add}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %87 = "func.call"(%83, %83) <{callee = @matmul_generic}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %88 = "func.call"(%83, %83) <{callee = @matmul_named}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %89 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<16x29xf32>}> : () -> tensor<16x29xf32>
    %90 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<3x4xf32>}> : () -> tensor<3x4xf32>
    %91 = "func.call"(%71) <{callee = @reverse_from_3}> : (tensor<?xf32>) -> tensor<?xf32>
    %92 = "arith.constant"() <{value = dense<1.000000e+00> : tensor<0xf32>}> : () -> tensor<0xf32>
    %93 = "tensor.cast"(%92) : (tensor<0xf32>) -> tensor<?xf32>
    %94 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<0x5xf32>}> : () -> tensor<0x5xf32>
    %95 = "tensor.cast"(%94) : (tensor<0x5xf32>) -> tensor<?x?xf32>
    %96 = "func.call"(%93) <{callee = @fill_empty_1d}> : (tensor<?xf32>) -> tensor<?xf32>
    %97 = "func.call"(%71, %71) <{callee = @simple_add}> : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    %98 = "func.call"(%95) <{callee = @fill_empty_2d}> : (tensor<?x?xf32>) -> tensor<?x?xf32>
    %99 = "func.call"(%89, %90) <{callee = @conv}> : (tensor<16x29xf32>, tensor<3x4xf32>) -> tensor<5x7xf32>
    %100 = "func.call"(%72) <{callee = @reverse_from_3}> : (tensor<?xf32>) -> tensor<?xf32>
    %101 = "func.call"(%84, %83) <{callee = @matmul_named}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %102 = "func.call"(%84, %83) <{callee = @matmul_generic}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %103 = "func.call"(%80, %80) <{callee = @broadcast_add}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %104 = "func.call"(%80, %83) <{callee = @broadcast_add}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    %105 = "func.call"(%82, %81) <{callee = @broadcast_add}> : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>, sym_name = "simple_add"}> ({
  ^bb0(%arg37: tensor<?xf32>, %arg38: tensor<?xf32>):
    %67 = "linalg.generic"(%arg37, %arg38) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg39: f32, %arg40: f32):
      %68 = "arith.addf"(%arg39, %arg40) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%68) : (f32) -> ()
    }) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%67) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "broadcast_add"}> ({
  ^bb0(%arg24: tensor<?x?xf32>, %arg25: tensor<?x?xf32>):
    %32 = "arith.constant"() <{value = 0 : index}> : () -> index
    %33 = "tensor.dim"(%arg24, %32) : (tensor<?x?xf32>, index) -> index
    %34 = "tensor.dim"(%arg25, %32) : (tensor<?x?xf32>, index) -> index
    %35 = "arith.maxui"(%33, %34) : (index, index) -> index
    %36 = "arith.constant"() <{value = 1 : index}> : () -> index
    %37 = "tensor.dim"(%arg24, %36) : (tensor<?x?xf32>, index) -> index
    %38 = "tensor.dim"(%arg25, %36) : (tensor<?x?xf32>, index) -> index
    %39 = "arith.maxui"(%37, %38) : (index, index) -> index
    %40 = "tensor.dim"(%arg24, %32) : (tensor<?x?xf32>, index) -> index
    %41 = "arith.cmpi"(%40, %36) <{predicate = 0 : i64}> : (index, index) -> i1
    %42 = "scf.if"(%41) ({
      %64 = "tensor.dim"(%arg24, %36) : (tensor<?x?xf32>, index) -> index
      %65 = "tensor.empty"(%35, %64) : (index, index) -> tensor<?x?xf32>
      %66 = "linalg.generic"(%arg24, %65) <{indexing_maps = [#map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg35: f32, %arg36: f32):
        "linalg.yield"(%arg35) : (f32) -> ()
      }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
      "scf.yield"(%66) : (tensor<?x?xf32>) -> ()
    }, {
      "scf.yield"(%arg24) : (tensor<?x?xf32>) -> ()
    }) : (i1) -> tensor<?x?xf32>
    %43 = "tensor.dim"(%42, %36) : (tensor<?x?xf32>, index) -> index
    %44 = "arith.cmpi"(%43, %36) <{predicate = 0 : i64}> : (index, index) -> i1
    %45 = "scf.if"(%44) ({
      %61 = "tensor.dim"(%42, %32) : (tensor<?x?xf32>, index) -> index
      %62 = "tensor.empty"(%61, %39) : (index, index) -> tensor<?x?xf32>
      %63 = "linalg.generic"(%42, %62) <{indexing_maps = [#map3, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg33: f32, %arg34: f32):
        "linalg.yield"(%arg33) : (f32) -> ()
      }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
      "scf.yield"(%63) : (tensor<?x?xf32>) -> ()
    }, {
      "scf.yield"(%42) : (tensor<?x?xf32>) -> ()
    }) : (i1) -> tensor<?x?xf32>
    %46 = "tensor.dim"(%arg25, %32) : (tensor<?x?xf32>, index) -> index
    %47 = "arith.cmpi"(%46, %36) <{predicate = 0 : i64}> : (index, index) -> i1
    %48 = "scf.if"(%47) ({
      %58 = "tensor.dim"(%arg25, %36) : (tensor<?x?xf32>, index) -> index
      %59 = "tensor.empty"(%35, %58) : (index, index) -> tensor<?x?xf32>
      %60 = "linalg.generic"(%arg25, %59) <{indexing_maps = [#map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg31: f32, %arg32: f32):
        "linalg.yield"(%arg31) : (f32) -> ()
      }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
      "scf.yield"(%60) : (tensor<?x?xf32>) -> ()
    }, {
      "scf.yield"(%arg25) : (tensor<?x?xf32>) -> ()
    }) : (i1) -> tensor<?x?xf32>
    %49 = "tensor.dim"(%48, %36) : (tensor<?x?xf32>, index) -> index
    %50 = "arith.cmpi"(%49, %36) <{predicate = 0 : i64}> : (index, index) -> i1
    %51 = "scf.if"(%50) ({
      %55 = "tensor.dim"(%48, %32) : (tensor<?x?xf32>, index) -> index
      %56 = "tensor.empty"(%55, %39) : (index, index) -> tensor<?x?xf32>
      %57 = "linalg.generic"(%48, %56) <{indexing_maps = [#map3, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
      ^bb0(%arg29: f32, %arg30: f32):
        "linalg.yield"(%arg29) : (f32) -> ()
      }) : (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
      "scf.yield"(%57) : (tensor<?x?xf32>) -> ()
    }, {
      "scf.yield"(%48) : (tensor<?x?xf32>) -> ()
    }) : (i1) -> tensor<?x?xf32>
    %52 = "tensor.empty"(%35, %39) : (index, index) -> tensor<?x?xf32>
    %53 = "linalg.generic"(%45, %51, %52) <{indexing_maps = [#map2, #map2, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg26: f32, %arg27: f32, %arg28: f32):
      %54 = "arith.addf"(%arg26, %arg27) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%54) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%53) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "matmul_generic"}> ({
  ^bb0(%arg19: tensor<?x?xf32>, %arg20: tensor<?x?xf32>):
    %23 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %24 = "arith.constant"() <{value = 0 : index}> : () -> index
    %25 = "arith.constant"() <{value = 1 : index}> : () -> index
    %26 = "tensor.dim"(%arg19, %24) : (tensor<?x?xf32>, index) -> index
    %27 = "tensor.dim"(%arg20, %25) : (tensor<?x?xf32>, index) -> index
    %28 = "tensor.splat"(%23, %26, %27) : (f32, index, index) -> tensor<?x?xf32>
    %29 = "linalg.generic"(%arg19, %arg20, %28) <{indexing_maps = [#map4, #map5, #map6], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg21: f32, %arg22: f32, %arg23: f32):
      %30 = "arith.mulf"(%arg21, %arg22) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %31 = "arith.addf"(%arg23, %30) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%31) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%29) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "matmul_named"}> ({
  ^bb0(%arg14: tensor<?x?xf32>, %arg15: tensor<?x?xf32>):
    %14 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %15 = "arith.constant"() <{value = 0 : index}> : () -> index
    %16 = "arith.constant"() <{value = 1 : index}> : () -> index
    %17 = "tensor.dim"(%arg14, %15) : (tensor<?x?xf32>, index) -> index
    %18 = "tensor.dim"(%arg15, %16) : (tensor<?x?xf32>, index) -> index
    %19 = "tensor.splat"(%14, %17, %18) : (f32, index, index) -> tensor<?x?xf32>
    %20 = "linalg.matmul"(%arg14, %arg15, %19) <{indexing_maps = [#map4, #map5, #map6], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg16: f32, %arg17: f32, %arg18: f32):
      %21 = "arith.mulf"(%arg16, %arg17) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %22 = "arith.addf"(%arg18, %21) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%22) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%20) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<16x29xf32>, tensor<3x4xf32>) -> tensor<5x7xf32>, sym_name = "conv"}> ({
  ^bb0(%arg9: tensor<16x29xf32>, %arg10: tensor<3x4xf32>):
    %9 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %10 = "tensor.splat"(%9) : (f32) -> tensor<5x7xf32>
    %11 = "linalg.generic"(%arg9, %arg10, %10) <{indexing_maps = [#map7, #map8, #map9], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>, #linalg.iterator_type<reduction>, #linalg.iterator_type<reduction>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg11: f32, %arg12: f32, %arg13: f32):
      %12 = "arith.mulf"(%arg11, %arg12) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %13 = "arith.addf"(%arg13, %12) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%13) : (f32) -> ()
    }) : (tensor<16x29xf32>, tensor<3x4xf32>, tensor<5x7xf32>) -> tensor<5x7xf32>
    "func.return"(%11) : (tensor<5x7xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "reverse_from_3"}> ({
  ^bb0(%arg6: tensor<?xf32>):
    %4 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %5 = "arith.constant"() <{value = 0 : index}> : () -> index
    %6 = "tensor.dim"(%arg6, %5) : (tensor<?xf32>, index) -> index
    %7 = "tensor.splat"(%4, %6) : (f32, index) -> tensor<?xf32>
    %8 = "linalg.generic"(%arg6, %7) <{indexing_maps = [#map10, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg7: f32, %arg8: f32):
      "linalg.yield"(%arg7) : (f32) -> ()
    }) : (tensor<?xf32>, tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%8) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<?xf32>, sym_name = "fill_empty_1d"}> ({
  ^bb0(%arg3: tensor<?xf32>):
    %2 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %3 = "linalg.fill"(%2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      "linalg.yield"(%arg4) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    "func.return"(%3) : (tensor<?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "fill_empty_2d"}> ({
  ^bb0(%arg0: tensor<?x?xf32>):
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "linalg.fill"(%0, %arg0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg1: f32, %arg2: f32):
      "linalg.yield"(%arg1) : (f32) -> ()
    }) : (f32, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%1) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_9 {
            input: r#"func.func @gather_scatter(
    %dest : tensor<4x5x6xf32>, %indices: tensor<1x3x2xindex>, %indices_i32: tensor<1x3x2xi32>) {
  %gathered = tensor.gather %dest[%indices_i32] gather_dims([1, 2]) unique:
    (tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<1x3x4x1x1xf32>
  %rank_reduced_gathered = tensor.gather %dest[%indices] gather_dims([1, 2]) unique:
    (tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<1x3x4xf32>

  %scattered = tensor.scatter %gathered into %dest[%indices]
      scatter_dims([1, 2]) unique:
    (tensor<1x3x4x1x1xf32>, tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<4x5x6xf32>
  %rank_reduced_scattered = tensor.scatter %rank_reduced_gathered into %dest[%indices_i32]
      scatter_dims([1, 2]) unique:
    (tensor<1x3x4xf32>, tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<4x5x6xf32>
  return
}
"#,
            custom: r#"module {
  func.func @gather_scatter(%arg0: tensor<4x5x6xf32>, %arg1: tensor<1x3x2xindex>, %arg2: tensor<1x3x2xi32>) {
    %gather = tensor.gather %arg0[%arg2] gather_dims([1, 2]) unique : (tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<1x3x4x1x1xf32>
    %gather_0 = tensor.gather %arg0[%arg1] gather_dims([1, 2]) unique : (tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<1x3x4xf32>
    %scatter = tensor.scatter %gather into %arg0[%arg1] scatter_dims([1, 2]) unique : (tensor<1x3x4x1x1xf32>, tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<4x5x6xf32>
    %scatter_1 = tensor.scatter %gather_0 into %arg0[%arg2] scatter_dims([1, 2]) unique : (tensor<1x3x4xf32>, tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<4x5x6xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x5x6xf32>, tensor<1x3x2xindex>, tensor<1x3x2xi32>) -> (), sym_name = "gather_scatter"}> ({
  ^bb0(%arg0: tensor<4x5x6xf32>, %arg1: tensor<1x3x2xindex>, %arg2: tensor<1x3x2xi32>):
    %0 = "tensor.gather"(%arg0, %arg2) <{gather_dims = array<i64: 1, 2>, unique}> : (tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<1x3x4x1x1xf32>
    %1 = "tensor.gather"(%arg0, %arg1) <{gather_dims = array<i64: 1, 2>, unique}> : (tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<1x3x4xf32>
    %2 = "tensor.scatter"(%0, %arg0, %arg1) <{scatter_dims = array<i64: 1, 2>, unique}> : (tensor<1x3x4x1x1xf32>, tensor<4x5x6xf32>, tensor<1x3x2xindex>) -> tensor<4x5x6xf32>
    %3 = "tensor.scatter"(%1, %arg0, %arg2) <{scatter_dims = array<i64: 1, 2>, unique}> : (tensor<1x3x4xf32>, tensor<4x5x6xf32>, tensor<1x3x2xi32>) -> tensor<4x5x6xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensor_dialect_cover_10 {
            input: r#"func.func @tensor_bitcast_chain_ok(%input: tensor<2xi32>) -> tensor<2xf32> {
  %0 = tensor.bitcast %input : tensor<2xi32> to tensor<2xui32>
  %1 = tensor.bitcast %0 : tensor<2xui32> to tensor<2xf32>
  return %1 : tensor<2xf32>
}
"#,
            custom: r#"module {
  func.func @tensor_bitcast_chain_ok(%arg0: tensor<2xi32>) -> tensor<2xf32> {
    %0 = tensor.bitcast %arg0 : tensor<2xi32> to tensor<2xui32>
    %1 = tensor.bitcast %0 : tensor<2xui32> to tensor<2xf32>
    return %1 : tensor<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xi32>) -> tensor<2xf32>, sym_name = "tensor_bitcast_chain_ok"}> ({
  ^bb0(%arg0: tensor<2xi32>):
    %0 = "tensor.bitcast"(%arg0) : (tensor<2xi32>) -> tensor<2xui32>
    %1 = "tensor.bitcast"(%0) : (tensor<2xui32>) -> tensor<2xf32>
    "func.return"(%1) : (tensor<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify tensor_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, tensor<*xf32>) -> index, sym_name = "extract_from_tensor.generate"}> ({
  ^bb0(%arg0: index, %arg1: tensor<*xf32>):
    %0 = "tensor.rank"(%arg1) : (tensor<*xf32>) -> index
    %1 = "tensor.generate"(%0) ({
    ^bb0(%arg2: index):
      %3 = "tensor.dim"(%arg1, %arg2) : (tensor<*xf32>, index) -> index
    }) : (index) -> tensor<?xindex>
    %2 = "tensor.extract"(%1, %arg0) : (tensor<?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"block with no terminator, has %3 = "tensor.dim"(%arg1, %arg2) : (tensor<*xf32>, index) -> index"#,
        }
        reject_verify tensor_rule_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, tensor<*xf32>) -> index, sym_name = "extract_from_tensor.generate"}> ({
  ^bb0(%arg0: index, %arg1: tensor<*xf32>):
    %0 = "tensor.rank"(%arg1) : (tensor<*xf32>) -> index
    "tensor.yield"(%3) : (index) -> ()
    %1 = "tensor.generate"(%0) ({
    ^bb0(%arg2: index):
      %3 = "tensor.dim"(%arg1, %arg2) : (tensor<*xf32>, index) -> index
    }) : (index) -> tensor<?xindex>
    %2 = "tensor.extract"(%1, %arg0) : (tensor<?xindex>, index) -> index
    "func.return"(%2) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'tensor.yield' op expects parent op to be one of 'tensor.generate, tensor.pad'"#,
        }
    }
}
