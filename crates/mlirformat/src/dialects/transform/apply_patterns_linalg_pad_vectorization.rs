#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Apply patterns that vectorize tensor.pad.
///
/// These patterns rewrite tensor.pad Ops using vector.transfer_read and
/// vector.transfer_write operations. This is done either by:
///   1. Folding tensor.pad with an existing vector.transfer_read /
///   vector.transfer_write Op (generated prior to running these patterns).
///   2. Rewriting it (when matched together with q tensor.insert_slice
///   consumer Op) as a vector.transfer_read + vector.transfer_write pair.
///
/// In both cases, these patterns look at producers and consumers for the
/// matched tensor.pad Op to find opportunities for vectorization.
#[mlir::op(
    "transform.apply_patterns.linalg.pad_vectorization",
    format = "attr-dict"
)]
pub struct ApplyPadVectorizationPatternsOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_linalg_pad_vectorization_accept_0 {
            input: r#"func.func @pad_and_transfer_read(%arg0: tensor<5x6xf32>) -> vector<7x9xf32> {
  %c0 = arith.constant 0 : index
  %c5 = arith.constant 5.0 : f32
  %c6 = arith.constant 6.0 : f32
  %0 = tensor.pad %arg0 low[0, 0] high[5, 7] {
    ^bb0(%arg1: index, %arg2: index):
      tensor.yield %c5 : f32
  } : tensor<5x6xf32> to tensor<10x13xf32>
  %1 = vector.transfer_read %0[%c0, %c0], %c6
      : tensor<10x13xf32>, vector<7x9xf32>
  return %1 : vector<7x9xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.op<"func.func">

    transform.apply_patterns to %func_op {
      transform.apply_patterns.linalg.pad_vectorization
    } : !transform.op<"func.func">
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func @pad_and_transfer_read(%arg0: tensor<5x6xf32>) -> vector<7x9xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 5.000000e+00 : f32
    %cst_0 = arith.constant 6.000000e+00 : f32
    %padded = tensor.pad %arg0 low[0, 0] high[5, 7] {
    ^bb0(%arg1: index, %arg2: index):
      tensor.yield %cst : f32
    } : tensor<5x6xf32> to tensor<10x13xf32>
    %0 = vector.transfer_read %padded[%c0, %c0], %cst_0 : tensor<10x13xf32>, vector<7x9xf32>
    return %0 : vector<7x9xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
      transform.apply_patterns to %0 {
        transform.apply_patterns.linalg.pad_vectorization
      } : !transform.op<"func.func">
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<5x6xf32>) -> vector<7x9xf32>, sym_name = "pad_and_transfer_read"}> ({
  ^bb0(%arg1: tensor<5x6xf32>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 5.000000e+00 : f32}> : () -> f32
    %3 = "arith.constant"() <{value = 6.000000e+00 : f32}> : () -> f32
    %4 = "tensor.pad"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>, static_high = array<i64: 5, 7>, static_low = array<i64: 0, 0>}> ({
    ^bb0(%arg2: index, %arg3: index):
      "tensor.yield"(%2) : (f32) -> ()
    }) : (tensor<5x6xf32>) -> tensor<10x13xf32>
    %5 = "vector.transfer_read"(%4, %1, %1, %3) <{in_bounds = [false, false], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (tensor<10x13xf32>, index, index, f32) -> vector<7x9xf32>
    "func.return"(%5) : (vector<7x9xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.linalg.pad_vectorization"() : () -> ()
      }) : (!transform.op<"func.func">) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept apply_patterns_linalg_pad_vectorization_accept_1 {
            input: r#"func.func private @make_vector() -> tensor<12x13xf32>

func.func @pad_and_insert_slice_source(
    %arg0: tensor<5x6xf32>) -> tensor<12x13xf32> {
  %c0 = arith.constant 0 : index
  %c5 = arith.constant 5.0 : f32
  %0 = tensor.pad %arg0 low[0, 0] high[2, 3] {
    ^bb0(%arg2: index, %arg3: index):
      tensor.yield %c5 : f32
  } : tensor<5x6xf32> to tensor<7x9xf32>
  %1 = call @make_vector() : () -> tensor<12x13xf32>
  %r = tensor.insert_slice %0 into %1[0, 0][7, 9][1, 1] : tensor<7x9xf32> into tensor<12x13xf32>
  return %r : tensor<12x13xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.op<"func.func">

    transform.apply_patterns to %func_op {
      transform.apply_patterns.linalg.pad_vectorization
    } : !transform.op<"func.func">
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func private @make_vector() -> tensor<12x13xf32>
  func.func @pad_and_insert_slice_source(%arg0: tensor<5x6xf32>) -> tensor<12x13xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 5.000000e+00 : f32
    %padded = tensor.pad %arg0 low[0, 0] high[2, 3] {
    ^bb0(%arg1: index, %arg2: index):
      tensor.yield %cst : f32
    } : tensor<5x6xf32> to tensor<7x9xf32>
    %0 = call @make_vector() : () -> tensor<12x13xf32>
    %inserted_slice = tensor.insert_slice %padded into %0[0, 0] [7, 9] [1, 1] : tensor<7x9xf32> into tensor<12x13xf32>
    return %inserted_slice : tensor<12x13xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
      transform.apply_patterns to %0 {
        transform.apply_patterns.linalg.pad_vectorization
      } : !transform.op<"func.func">
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<12x13xf32>, sym_name = "make_vector", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (tensor<5x6xf32>) -> tensor<12x13xf32>, sym_name = "pad_and_insert_slice_source"}> ({
  ^bb0(%arg1: tensor<5x6xf32>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 5.000000e+00 : f32}> : () -> f32
    %3 = "tensor.pad"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>, static_high = array<i64: 2, 3>, static_low = array<i64: 0, 0>}> ({
    ^bb0(%arg2: index, %arg3: index):
      "tensor.yield"(%2) : (f32) -> ()
    }) : (tensor<5x6xf32>) -> tensor<7x9xf32>
    %4 = "func.call"() <{callee = @make_vector}> : () -> tensor<12x13xf32>
    %5 = "tensor.insert_slice"(%3, %4) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 7, 9>, static_strides = array<i64: 1, 1>}> : (tensor<7x9xf32>, tensor<12x13xf32>) -> tensor<12x13xf32>
    "func.return"(%5) : (tensor<12x13xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.linalg.pad_vectorization"() : () -> ()
      }) : (!transform.op<"func.func">) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept apply_patterns_linalg_pad_vectorization_accept_2 {
            input: r#"func.func private @make_vector() -> tensor<12x13xf32>



func.func @pad_and_insert_slice_dest(
    %arg0: tensor<1x5x6xf32>) -> tensor<1x12x13xf32> {
  %c5 = arith.constant 5.0 : f32
  %0 = tensor.pad %arg0 low[0, 0, 0] high[0, 7, 7] {
    ^bb0(%arg2: index, %arg3: index, %arg4: index):
      tensor.yield %c5 : f32
  } : tensor<1x5x6xf32> to tensor<1x12x13xf32>
  %1 = call @make_vector() : () -> tensor<12x13xf32>
  %r = tensor.insert_slice %1 into %0[0, 0, 0][1, 12, 13][1, 1, 1] : tensor<12x13xf32> into tensor<1x12x13xf32>
  return %r : tensor<1x12x13xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %arg1 : (!transform.any_op) -> !transform.op<"func.func">

    transform.apply_patterns to %func_op {
      transform.apply_patterns.linalg.pad_vectorization
    } : !transform.op<"func.func">
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func private @make_vector() -> tensor<12x13xf32>
  func.func @pad_and_insert_slice_dest(%arg0: tensor<1x5x6xf32>) -> tensor<1x12x13xf32> {
    %cst = arith.constant 5.000000e+00 : f32
    %padded = tensor.pad %arg0 low[0, 0, 0] high[0, 7, 7] {
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      tensor.yield %cst : f32
    } : tensor<1x5x6xf32> to tensor<1x12x13xf32>
    %0 = call @make_vector() : () -> tensor<12x13xf32>
    %inserted_slice = tensor.insert_slice %0 into %padded[0, 0, 0] [1, 12, 13] [1, 1, 1] : tensor<12x13xf32> into tensor<1x12x13xf32>
    return %inserted_slice : tensor<1x12x13xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
      transform.apply_patterns to %0 {
        transform.apply_patterns.linalg.pad_vectorization
      } : !transform.op<"func.func">
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<12x13xf32>, sym_name = "make_vector", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1x5x6xf32>) -> tensor<1x12x13xf32>, sym_name = "pad_and_insert_slice_dest"}> ({
  ^bb0(%arg1: tensor<1x5x6xf32>):
    %1 = "arith.constant"() <{value = 5.000000e+00 : f32}> : () -> f32
    %2 = "tensor.pad"(%arg1) <{operandSegmentSizes = array<i32: 1, 0, 0>, static_high = array<i64: 0, 7, 7>, static_low = array<i64: 0, 0, 0>}> ({
    ^bb0(%arg2: index, %arg3: index, %arg4: index):
      "tensor.yield"(%1) : (f32) -> ()
    }) : (tensor<1x5x6xf32>) -> tensor<1x12x13xf32>
    %3 = "func.call"() <{callee = @make_vector}> : () -> tensor<12x13xf32>
    %4 = "tensor.insert_slice"(%3, %2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>, static_offsets = array<i64: 0, 0, 0>, static_sizes = array<i64: 1, 12, 13>, static_strides = array<i64: 1, 1, 1>}> : (tensor<12x13xf32>, tensor<1x12x13xf32>) -> tensor<1x12x13xf32>
    "func.return"(%4) : (tensor<1x12x13xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
      "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
        "transform.apply_patterns.linalg.pad_vectorization"() : () -> ()
      }) : (!transform.op<"func.func">) -> ()
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
