#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.input`: Captures input operand(s) of a structured operation
///
/// Produces a transform dialect value depending on the result type:
///
///   - If the result type is a value handle, it will be associated with the input
///     operand(s) of the payload operation associated with the operand handle.
///   - If the result type is an operation handle, it will be associated with the
///     operation defining the input operand(s) of the payload operation associated
///     with the operand handle.
///   - If the result type is an affine map parameter type, it will be associated
///     with the indexing map that corresponds to the input operand(s) of the
///     payload operation associated with the operand handle.
///
/// For example, given the following operation:
///
/// ```mlir
/// %arg1 = some.op
/// linalg.matmul ins(%arg1, %arg2 : ...) outs(%arg3 : ...)
/// ```
///
/// in case of a successful match for operand 0 this operation will return, for
/// each of the respective cases above:
///
///   - A handle to `%arg1` if the result is a value handle.
///   - A handle to `some.op` if the result is an operation handle.
///   - A parameter containing the LHS map of the matrix multiplication, i.e.
///     `affine_map<(d0, d1, d2) -> (d0, d2)>` if the result is an affine
///     map parameter.
///
/// The match succeeds if the conditions specified as attributes succeed.
///
///
///  The following input specifications are supported:
///
///   * `all`: all inputs are checked and captured;
///   * list of integers: the listed inputs are checked and captured;
///   * `except(` list of integers `)`: all inputs except the
///     specified ones are checked and captured.
///
/// Negative indexes are interpreted by counting values from the last one
/// (similarly to Python). For example, `-1` means the last input and
/// `except(-1)` means all inputs but the last. Indexes must be unique,
/// including after interpretation of negative ones.
///
/// Produces a silenceable failure in case of index overflow, including backward
/// counting.
///
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if all input indexes are in bounds, produces a silenceable failure
/// otherwise. Additionally, when the result is an operation handle, produces a
/// silenceable failure if the input specification defines more than one input
/// or if the operand is not an operation result.
#[mlir::op(
    "transform.match.structured.input",
    format = "$operand_handle `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($result))",
    results(result)
)]
pub struct MatchStructuredInputOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(dense = "i64")]
    pub raw_position_list: Attribute<'a>,
    pub is_inverted: bool,
    pub is_all: bool,
    pub permutation: bool,
    pub projected_permutation: bool,
    pub operand_handle_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_input_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_input_indexing_map(%arg0: !transform.any_op {transform.readonly})
      -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0
         : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.input %arg1[0]  : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @match_init_indexing_map(%arg0: !transform.any_op {transform.readonly})
      -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0
         : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0]  : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }

  transform.named_sequence @print_indexing_map_1(%arg0: !transform.affine_map {transform.readonly},
                                               %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 1" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield
  }
  transform.named_sequence @print_indexing_map_2(%arg0: !transform.affine_map {transform.readonly},
                                               %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 2" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %3 = transform.foreach_match in %arg0 @match_input_indexing_map -> @print_indexing_map_1 : (!transform.any_op) -> !transform.any_op
    %4 = transform.foreach_match in %3 @match_init_indexing_map -> @print_indexing_map_2 : (!transform.any_op) -> !transform.any_op
    transform.yield
  }

  func.func @payload(%lhs: tensor<32x32xf32>, %rhs: tensor<32x32xf32>)
            attributes { transform.target_tag = "start_here" } {
    %out = tensor.empty() : tensor<32x32xf32>
    %cst = arith.constant 1.0 : f32
    %res = linalg.fill ins(%cst : f32) outs(%out : tensor<32x32xf32>) -> tensor<32x32xf32>
    linalg.matmul ins(%lhs, %rhs : tensor<32x32xf32>, tensor<32x32xf32>) outs(%res : tensor<32x32xf32>) -> tensor<32x32xf32>
    return
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_input_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.input %arg1[0] : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @match_init_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @print_indexing_map_1(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 1" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @print_indexing_map_2(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 2" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_input_indexing_map -> @print_indexing_map_1 : (!transform.any_op) -> !transform.any_op
    %updated_root_0 = transform.foreach_match in %updated_root 
        @match_init_indexing_map -> @print_indexing_map_2 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>) attributes {transform.target_tag = "start_here"} {
    %0 = tensor.empty() : tensor<32x32xf32>
    %cst = arith.constant 1.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<32x32xf32>) -> tensor<32x32xf32>
    %2 = linalg.matmul ins(%arg0, %arg1 : tensor<32x32xf32>, tensor<32x32xf32>) outs(%1 : tensor<32x32xf32>) -> tensor<32x32xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_input_indexing_map"}> ({
  ^bb0(%arg14: !transform.any_op):
    %10 = "transform.match.structured"(%arg14) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg15: !transform.any_op):
      %11 = "transform.match.structured.input"(%arg15) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%11) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%10, %arg14) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_init_indexing_map"}> ({
  ^bb0(%arg12: !transform.any_op):
    %8 = "transform.match.structured"(%arg12) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg13: !transform.any_op):
      %9 = "transform.match.structured.init"(%arg13) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%9) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%8, %arg12) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_1"}> ({
  ^bb0(%arg10: !transform.affine_map, %arg11: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg10, %arg11) <{message = "indexing map 1"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_2"}> ({
  ^bb0(%arg8: !transform.affine_map, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "indexing map 2"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %6 = "transform.foreach_match"(%arg7) <{actions = [@print_indexing_map_1], matchers = [@match_input_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.foreach_match"(%6) <{actions = [@print_indexing_map_2], matchers = [@match_init_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<32x32xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "linalg.fill"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
    %3 = "linalg.matmul"(%arg0, %arg1, %2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_input_cover_0 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_input_indexing_map"}> ({
  ^bb0(%arg14: !transform.any_op):
    %10 = "transform.match.structured"(%arg14) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg15: !transform.any_op):
      %11 = "transform.match.structured.input"(%arg15) <{raw_position_list = array<i64: 0>, is_inverted}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%11) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%10, %arg14) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_init_indexing_map"}> ({
  ^bb0(%arg12: !transform.any_op):
    %8 = "transform.match.structured"(%arg12) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg13: !transform.any_op):
      %9 = "transform.match.structured.init"(%arg13) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%9) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%8, %arg12) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_1"}> ({
  ^bb0(%arg10: !transform.affine_map, %arg11: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg10, %arg11) <{message = "indexing map 1"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_2"}> ({
  ^bb0(%arg8: !transform.affine_map, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "indexing map 2"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %6 = "transform.foreach_match"(%arg7) <{actions = [@print_indexing_map_1], matchers = [@match_input_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.foreach_match"(%6) <{actions = [@print_indexing_map_2], matchers = [@match_init_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<32x32xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "linalg.fill"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
    %3 = "linalg.matmul"(%arg0, %arg1, %2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_input_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.input %arg1[except(0)] : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @match_init_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @print_indexing_map_1(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 1" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @print_indexing_map_2(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 2" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_input_indexing_map -> @print_indexing_map_1 : (!transform.any_op) -> !transform.any_op
    %updated_root_0 = transform.foreach_match in %updated_root 
        @match_init_indexing_map -> @print_indexing_map_2 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>) attributes {transform.target_tag = "start_here"} {
    %0 = tensor.empty() : tensor<32x32xf32>
    %cst = arith.constant 1.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<32x32xf32>) -> tensor<32x32xf32>
    %2 = linalg.matmul ins(%arg0, %arg1 : tensor<32x32xf32>, tensor<32x32xf32>) outs(%1 : tensor<32x32xf32>) -> tensor<32x32xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_input_indexing_map"}> ({
  ^bb0(%arg14: !transform.any_op):
    %10 = "transform.match.structured"(%arg14) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg15: !transform.any_op):
      %11 = "transform.match.structured.input"(%arg15) <{is_inverted, raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%11) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%10, %arg14) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_init_indexing_map"}> ({
  ^bb0(%arg12: !transform.any_op):
    %8 = "transform.match.structured"(%arg12) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg13: !transform.any_op):
      %9 = "transform.match.structured.init"(%arg13) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%9) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%8, %arg12) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_1"}> ({
  ^bb0(%arg10: !transform.affine_map, %arg11: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg10, %arg11) <{message = "indexing map 1"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_2"}> ({
  ^bb0(%arg8: !transform.affine_map, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "indexing map 2"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %6 = "transform.foreach_match"(%arg7) <{actions = [@print_indexing_map_1], matchers = [@match_input_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.foreach_match"(%6) <{actions = [@print_indexing_map_2], matchers = [@match_init_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<32x32xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "linalg.fill"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
    %3 = "linalg.matmul"(%arg0, %arg1, %2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_input_cover_1 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_input_indexing_map"}> ({
  ^bb0(%arg14: !transform.any_op):
    %10 = "transform.match.structured"(%arg14) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg15: !transform.any_op):
      %11 = "transform.match.structured.input"(%arg15) <{raw_position_list = array<i64: 0>, permutation}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%11) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%10, %arg14) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_init_indexing_map"}> ({
  ^bb0(%arg12: !transform.any_op):
    %8 = "transform.match.structured"(%arg12) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg13: !transform.any_op):
      %9 = "transform.match.structured.init"(%arg13) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%9) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%8, %arg12) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_1"}> ({
  ^bb0(%arg10: !transform.affine_map, %arg11: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg10, %arg11) <{message = "indexing map 1"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_2"}> ({
  ^bb0(%arg8: !transform.affine_map, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "indexing map 2"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %6 = "transform.foreach_match"(%arg7) <{actions = [@print_indexing_map_1], matchers = [@match_input_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.foreach_match"(%6) <{actions = [@print_indexing_map_2], matchers = [@match_init_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<32x32xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "linalg.fill"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
    %3 = "linalg.matmul"(%arg0, %arg1, %2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_input_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.input %arg1[0] {permutation} : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @match_init_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @print_indexing_map_1(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 1" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @print_indexing_map_2(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 2" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_input_indexing_map -> @print_indexing_map_1 : (!transform.any_op) -> !transform.any_op
    %updated_root_0 = transform.foreach_match in %updated_root 
        @match_init_indexing_map -> @print_indexing_map_2 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>) attributes {transform.target_tag = "start_here"} {
    %0 = tensor.empty() : tensor<32x32xf32>
    %cst = arith.constant 1.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<32x32xf32>) -> tensor<32x32xf32>
    %2 = linalg.matmul ins(%arg0, %arg1 : tensor<32x32xf32>, tensor<32x32xf32>) outs(%1 : tensor<32x32xf32>) -> tensor<32x32xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_input_indexing_map"}> ({
  ^bb0(%arg14: !transform.any_op):
    %10 = "transform.match.structured"(%arg14) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg15: !transform.any_op):
      %11 = "transform.match.structured.input"(%arg15) <{permutation, raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%11) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%10, %arg14) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_init_indexing_map"}> ({
  ^bb0(%arg12: !transform.any_op):
    %8 = "transform.match.structured"(%arg12) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg13: !transform.any_op):
      %9 = "transform.match.structured.init"(%arg13) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%9) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%8, %arg12) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_1"}> ({
  ^bb0(%arg10: !transform.affine_map, %arg11: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg10, %arg11) <{message = "indexing map 1"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_2"}> ({
  ^bb0(%arg8: !transform.affine_map, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "indexing map 2"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %6 = "transform.foreach_match"(%arg7) <{actions = [@print_indexing_map_1], matchers = [@match_input_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.foreach_match"(%6) <{actions = [@print_indexing_map_2], matchers = [@match_init_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<32x32xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "linalg.fill"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
    %3 = "linalg.matmul"(%arg0, %arg1, %2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_input_cover_2 {
            input: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_input_indexing_map"}> ({
  ^bb0(%arg14: !transform.any_op):
    %10 = "transform.match.structured"(%arg14) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg15: !transform.any_op):
      %11 = "transform.match.structured.input"(%arg15) <{raw_position_list = array<i64: 0>, projected_permutation}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%11) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%10, %arg14) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_init_indexing_map"}> ({
  ^bb0(%arg12: !transform.any_op):
    %8 = "transform.match.structured"(%arg12) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg13: !transform.any_op):
      %9 = "transform.match.structured.init"(%arg13) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%9) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%8, %arg12) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_1"}> ({
  ^bb0(%arg10: !transform.affine_map, %arg11: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg10, %arg11) <{message = "indexing map 1"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_2"}> ({
  ^bb0(%arg8: !transform.affine_map, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "indexing map 2"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %6 = "transform.foreach_match"(%arg7) <{actions = [@print_indexing_map_1], matchers = [@match_input_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.foreach_match"(%6) <{actions = [@print_indexing_map_2], matchers = [@match_init_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<32x32xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "linalg.fill"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
    %3 = "linalg.matmul"(%arg0, %arg1, %2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_input_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.input %arg1[0] {projected_permutation} : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @match_init_indexing_map(%arg0: !transform.any_op {transform.readonly}) -> (!transform.affine_map, !transform.any_op) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.affine_map {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] : (!transform.any_op) -> !transform.affine_map
      transform.match.structured.yield %1 : !transform.affine_map
    }
    transform.yield %0, %arg0 : !transform.affine_map, !transform.any_op
  }
  transform.named_sequence @print_indexing_map_1(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 1" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @print_indexing_map_2(%arg0: !transform.affine_map {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "indexing map 2" at %arg1 : !transform.affine_map, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_input_indexing_map -> @print_indexing_map_1 : (!transform.any_op) -> !transform.any_op
    %updated_root_0 = transform.foreach_match in %updated_root 
        @match_init_indexing_map -> @print_indexing_map_2 : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>) attributes {transform.target_tag = "start_here"} {
    %0 = tensor.empty() : tensor<32x32xf32>
    %cst = arith.constant 1.000000e+00 : f32
    %1 = linalg.fill ins(%cst : f32) outs(%0 : tensor<32x32xf32>) -> tensor<32x32xf32>
    %2 = linalg.matmul ins(%arg0, %arg1 : tensor<32x32xf32>, tensor<32x32xf32>) outs(%1 : tensor<32x32xf32>) -> tensor<32x32xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_input_indexing_map"}> ({
  ^bb0(%arg14: !transform.any_op):
    %10 = "transform.match.structured"(%arg14) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg15: !transform.any_op):
      %11 = "transform.match.structured.input"(%arg15) <{projected_permutation, raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%11) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%10, %arg14) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.affine_map, !transform.any_op), sym_name = "match_init_indexing_map"}> ({
  ^bb0(%arg12: !transform.any_op):
    %8 = "transform.match.structured"(%arg12) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg13: !transform.any_op):
      %9 = "transform.match.structured.init"(%arg13) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.affine_map
      "transform.match.structured.yield"(%9) : (!transform.affine_map) -> ()
    }) : (!transform.any_op) -> !transform.affine_map
    "transform.yield"(%8, %arg12) : (!transform.affine_map, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_1"}> ({
  ^bb0(%arg10: !transform.affine_map, %arg11: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg10, %arg11) <{message = "indexing map 1"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.affine_map, !transform.any_op) -> (), sym_name = "print_indexing_map_2"}> ({
  ^bb0(%arg8: !transform.affine_map, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "indexing map 2"}> : (!transform.affine_map, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %6 = "transform.foreach_match"(%arg7) <{actions = [@print_indexing_map_1], matchers = [@match_input_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    %7 = "transform.foreach_match"(%6) <{actions = [@print_indexing_map_2], matchers = [@match_init_indexing_map]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<32x32xf32>, tensor<32x32xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<32x32xf32>, %arg1: tensor<32x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<32x32xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "linalg.fill"(%1, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<32x32xf32>) -> tensor<32x32xf32>
    %3 = "linalg.matmul"(%arg0, %arg1, %2) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %4 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %5 = "arith.addf"(%arg4, %4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%5) : (f32) -> ()
    }) : (tensor<32x32xf32>, tensor<32x32xf32>, tensor<32x32xf32>) -> tensor<32x32xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_input_variant_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %op : (!transform.any_op) -> !transform.any_op {
    ^bb0(%s: !transform.any_op):
      transform.match.structured.input %s[all] : !transform.any_op
      transform.match.structured.yield %s : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.input %arg1[all] : !transform.any_op
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "m"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.match.structured"(%arg0) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.input"(%arg1) <{is_all, raw_position_list = array<i64>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"(%arg1) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"(%0) : (!transform.any_op) -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
