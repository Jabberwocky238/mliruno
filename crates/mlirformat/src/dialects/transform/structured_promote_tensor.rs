#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.structured.promote_tensor`: Request a tensor value to live in a specific memory space after bufferization
///
/// Requests that a tensor value lives in a specific memory space for its
/// lifetime. This is achieved by allocating a new tensor in the desired
/// memory space with `bufferization.alloc_tensor` and optionally materializing
/// the source value into that allocation with
/// `bufferization.materialize_in_destination`. All uses of the original value
/// are then redirected to the promoted value.
///
/// The generated code for promoting tensor value %0 resembles the following:
///
///   %1 = bufferization.alloc_tensor(<dynamic dims of %0>)
///        { memory_space = memory_space }
///   // Note: the materialization is omitted if %0 is never read and is only
///   // written into (i.e., it behaves as a result tensor).
///   %2 = bufferization.materialize_in_destination %0 in %1
///   // ...
///   <all users of %0 now use %2 instead>
///
/// Deallocation is not handled by this transform.
///
/// Return modes:
/// - Produces a silenceable failure if the given handle does not point to
///   tensor-typed values.
/// - Succeeds otherwise and returns a handle to the promoted value(s), i.e.,
///   the result of materialization if present and the allocation otherwise.
#[mlir::op(
    "transform.structured.promote_tensor",
    format = "(`to` $memory_space^)? $tensor attr-dict `:` type($tensor)",
    results(promoted)
)]
pub struct PromoteTensorOp<'a> {
    #[slot(promoted)]
    pub tensor: ValueId,
    pub memory_space: Option<Attribute<'a>>,
    pub promoted: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept structured_promote_tensor_accept_0 {
            input: r#"func.func @promote_in0(%arg0: tensor<?x42xf32>, %arg1: tensor<42x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1: tensor<?x42xf32>, tensor<42x?xf32>)
                       outs(%arg2: tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%root: !transform.any_op) {
        %mm = transform.structured.match ops{["linalg.matmul"]} in %root
            : (!transform.any_op) -> !transform.any_op
        %op0 = transform.get_operand %mm[0]
            : (!transform.any_op) -> !transform.any_value
        transform.structured.promote_tensor to 1 %op0 : !transform.any_value
        transform.yield
    }
}
"#,
            custom: r#"module {
  func.func @promote_in0(%arg0: tensor<?x42xf32>, %arg1: tensor<42x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<?x42xf32>, tensor<42x?xf32>) outs(%arg2 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
      %2 = transform.structured.promote_tensor to 1 : i64 %1 : !transform.any_value
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "promote_in0"}> ({
  ^bb0(%arg1: tensor<?x42xf32>, %arg2: tensor<42x?xf32>, %arg3: tensor<?x?xf32>):
    %3 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %4 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg6, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%3) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %2 = "transform.structured.promote_tensor"(%1) <{memory_space = 1 : i64}> : (!transform.any_value) -> !transform.any_value
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_promote_tensor_accept_1 {
            input: r#"func.func @promote_out(%arg0: tensor<?x42xf32>, %arg1: tensor<?x42xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.add ins(%arg0, %arg1 : tensor<?x42xf32>, tensor<?x42xf32>)
                    outs(%arg2 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%root: !transform.any_op) {
        %la = transform.structured.match ops{["linalg.add"]} in %root
            : (!transform.any_op) -> !transform.any_op
        %init = transform.get_operand %la[2]
                : (!transform.any_op) -> !transform.any_value
        transform.structured.promote_tensor to 1 %init : !transform.any_value

        transform.yield
    }
}
"#,
            custom: r#"module {
  func.func @promote_out(%arg0: tensor<?x42xf32>, %arg1: tensor<?x42xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.add ins(%arg0, %arg1 : tensor<?x42xf32>, tensor<?x42xf32>) outs(%arg2 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["linalg.add"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_operand %0[2] : (!transform.any_op) -> !transform.any_value
      %2 = transform.structured.promote_tensor to 1 : i64 %1 : !transform.any_value
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x42xf32>, tensor<?x42xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "promote_out"}> ({
  ^bb0(%arg1: tensor<?x42xf32>, %arg2: tensor<?x42xf32>, %arg3: tensor<?x?xf32>):
    %3 = "linalg.add"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %4 = "arith.addf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<?x42xf32>, tensor<?x42xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%3) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 2>}> : (!transform.any_op) -> !transform.any_value
      %2 = "transform.structured.promote_tensor"(%1) <{memory_space = 1 : i64}> : (!transform.any_value) -> !transform.any_value
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_promote_tensor_accept_2 {
            input: r#"func.func @promote_in0_out_bufferize(%arg0: tensor<?x42xf32>, %arg1: tensor<42x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.add ins(%arg0, %arg1: tensor<?x42xf32>, tensor<42x?xf32>)
                    outs(%arg2: tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%root: !transform.any_op) {
        %la = transform.structured.match ops{["linalg.add"]} in %root
            : (!transform.any_op) -> !transform.any_op
        %op0 = transform.get_operand %la[0]
            : (!transform.any_op) -> !transform.any_value
        transform.structured.promote_tensor to 1 %op0 : !transform.any_value

        %init = transform.get_operand %la[2]
                : (!transform.any_op) -> !transform.any_value
        transform.structured.promote_tensor to 1 %init : !transform.any_value

        %func = transform.structured.match ops{["func.func"]} in %root
                : (!transform.any_op) -> !transform.any_op

        %bufferized = transform.bufferization.one_shot_bufferize %func
            : (!transform.any_op) -> !transform.any_op

        transform.yield
    }
}
"#,
            custom: r#"module {
  func.func @promote_in0_out_bufferize(%arg0: tensor<?x42xf32>, %arg1: tensor<42x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.add ins(%arg0, %arg1 : tensor<?x42xf32>, tensor<42x?xf32>) outs(%arg2 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["linalg.add"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
      %2 = transform.structured.promote_tensor to 1 : i64 %1 : !transform.any_value
      %3 = transform.get_operand %0[2] : (!transform.any_op) -> !transform.any_value
      %4 = transform.structured.promote_tensor to 1 : i64 %3 : !transform.any_value
      %5 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %6 = transform.bufferization.one_shot_bufferize %5 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "promote_in0_out_bufferize"}> ({
  ^bb0(%arg1: tensor<?x42xf32>, %arg2: tensor<42x?xf32>, %arg3: tensor<?x?xf32>):
    %7 = "linalg.add"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %8 = "arith.addf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%8) : (f32) -> ()
    }) : (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%7) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.add"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %2 = "transform.structured.promote_tensor"(%1) <{memory_space = 1 : i64}> : (!transform.any_value) -> !transform.any_value
      %3 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 2>}> : (!transform.any_op) -> !transform.any_value
      %4 = "transform.structured.promote_tensor"(%3) <{memory_space = 1 : i64}> : (!transform.any_value) -> !transform.any_value
      %5 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %6 = "transform.bufferization.one_shot_bufferize"(%5) <{allow_return_allocs_from_loops = false, allow_unknown_ops = false, bufferize_function_boundaries = false, check_parallel_regions = true, dump_alias_sets = false, memcpy_op = "memref.copy", print_conflicts = false, test_analysis_only = false}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept structured_promote_tensor_cover_0 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "promote_in0"}> ({
  ^bb0(%arg1: tensor<?x42xf32>, %arg2: tensor<42x?xf32>, %arg3: tensor<?x?xf32>):
    %3 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %4 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg6, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%3) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %2 = "transform.structured.promote_tensor"(%1) : (!transform.any_value) -> !transform.any_value
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @promote_in0(%arg0: tensor<?x42xf32>, %arg1: tensor<42x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.matmul ins(%arg0, %arg1 : tensor<?x42xf32>, tensor<42x?xf32>) outs(%arg2 : tensor<?x?xf32>) -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %0 = transform.structured.match ops{["linalg.matmul"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_operand %0[0] : (!transform.any_op) -> !transform.any_value
      %2 = transform.structured.promote_tensor %1 : !transform.any_value
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "promote_in0"}> ({
  ^bb0(%arg1: tensor<?x42xf32>, %arg2: tensor<42x?xf32>, %arg3: tensor<?x?xf32>):
    %3 = "linalg.matmul"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %4 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg6, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<?x42xf32>, tensor<42x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%3) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["linalg.matmul"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_operand"(%0) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %2 = "transform.structured.promote_tensor"(%1) : (!transform.any_value) -> !transform.any_value
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
