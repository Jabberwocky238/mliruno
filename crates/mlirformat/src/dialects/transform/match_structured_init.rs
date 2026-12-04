#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.init`: Captures init operand(s) of a structured operation
///
/// Produces a transform dialect value depending on the result type:
///   - If the result type is a value handle, it will be associated with the init
///     operand(s) of the payload operation associated with the operand handle.
///   - If the result type is an operation handle, it will be associated with the
///     operation defining the init operand(s) of the payload operation associated
///     with the operand handle.
///   - If the result type is an affine map parameter type, it will be associated
///     with the indexing map that corresponds to the init operand(s) of the
///     payload operation associated with the operand handle.
///
/// For example, given the following operation:
///
/// ```mlir
/// %arg3 = linalg.fill
/// linalg.matmul ins(%arg1, %arg2 : ...) outs(%arg3 : ...)
/// ```
///
/// in case of a successful match for init operand 0 this operation will return,
/// for each of the respective cases above:
///
///   - A handle to `%arg3` if the result is a value handle.
///   - A handle to `linalg.fill` if the result is an operation handle.
///   - A parameter containing the result map of the matrix multiplication, i.e.
///     `affine_map<(d0, d1, d2) -> (d0, d1)>` if the result is an affine
///     map parameter.
///
/// The match succeeds if the conditions specified as attributes succeed.
///
///
///  The following init specifications are supported:
///
///   * `all`: all inits are checked and captured;
///   * list of integers: the listed inits are checked and captured;
///   * `except(` list of integers `)`: all inits except the
///     specified ones are checked and captured.
///
/// Negative indexes are interpreted by counting values from the last one
/// (similarly to Python). For example, `-1` means the last init and
/// `except(-1)` means all inits but the last. Indexes must be unique,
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
/// Succeeds if all init(outs) indexes are in bounds, produces a silenceable
/// failure otherwise. Additionally, when the result is an operation handle,
/// produces a silenceable failure if the init(outs) specification defines
/// more than one init(outs) or if the operand is not an operation result.
#[mlir::op(
    "transform.match.structured.init",
    format = "$operand_handle `[`custom<TransformMatchDims>($raw_position_list, $is_inverted, $is_all)`]` attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($result))",
    results(result)
)]
pub struct MatchStructuredInitOp<'a> {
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
        accept match_structured_init_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_bitwidth(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>) {
    %bw = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.param<i64> {
    ^bb0(%arg1: !transform.any_op):
      %0 = transform.match.structured.init %arg1 [0] : (!transform.any_op) -> !transform.any_value
      %1 = transform.match.structured.elemental_bitwidth %0 : (!transform.any_value) -> !transform.param<i64>
      transform.match.structured.yield %1 : !transform.param<i64>
    }
    transform.yield %arg0, %bw : !transform.any_op, !transform.param<i64>
  }

  transform.named_sequence @print_bitwidth(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg1, "bitwidth:" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.yield
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    transform.foreach_match in %arg0 @match_bitwidth -> @print_bitwidth : (!transform.any_op) -> !transform.any_op
    transform.yield
  }

  func.func @payload(%f32: f32, %tf32: tensor<?xf32>,
                     %index: index, %tindex: tensor<?xindex>)
            attributes { transform.target_tag = "start_here" }  {
    linalg.fill ins(%f32: f32) outs(%tf32: tensor<?xf32>) -> tensor<?xf32>
    linalg.fill ins(%index: index) outs(%tindex: tensor<?xindex>) -> tensor<?xindex>
    return
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_bitwidth(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.param<i64> {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] : (!transform.any_op) -> !transform.any_value
      %2 = transform.match.structured.elemental_bitwidth %1 : (!transform.any_value) -> !transform.param<i64>
      transform.match.structured.yield %2 : !transform.param<i64>
    }
    transform.yield %arg0, %0 : !transform.any_op, !transform.param<i64>
  }
  transform.named_sequence @print_bitwidth(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg1, "bitwidth:" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_bitwidth -> @print_bitwidth : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>) attributes {transform.target_tag = "start_here"} {
    %0 = linalg.fill ins(%arg0 : f32) outs(%arg1 : tensor<?xf32>) -> tensor<?xf32>
    %1 = linalg.fill ins(%arg2 : index) outs(%arg3 : tensor<?xindex>) -> tensor<?xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>), sym_name = "match_bitwidth"}> ({
  ^bb0(%arg11: !transform.any_op):
    %3 = "transform.match.structured"(%arg11) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg12: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg12) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.elemental_bitwidth"(%4) : (!transform.any_value) -> !transform.param<i64>
      "transform.match.structured.yield"(%5) : (!transform.param<i64>) -> ()
    }) : (!transform.any_op) -> !transform.param<i64>
    "transform.yield"(%arg11, %3) : (!transform.any_op, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (), sym_name = "print_bitwidth"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg10, %arg9) <{message = "bitwidth:"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_bitwidth], matchers = [@match_bitwidth]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, index, tensor<?xindex>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1 = "linalg.fill"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "linalg.yield"(%arg4) : (index) -> ()
    }) : (index, tensor<?xindex>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_init_cover_0 {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_init(%arg0: !transform.any_op {transform.readonly})
      -> (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) {
    %outs:3 = transform.match.structured failures(suppress) %arg0
      : (!transform.any_op) -> (!transform.any_value, !transform.any_value, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      %0 = transform.match.structured.init %arg1 [0] : (!transform.any_op) -> !transform.any_value
      %1 = transform.match.structured.init %arg1 [all] : (!transform.any_op) -> !transform.any_value
      %2 = transform.match.structured.init %arg1 [0] : (!transform.any_op) -> !transform.any_op
      transform.match.structured.yield %0, %1, %2 : !transform.any_value, !transform.any_value, !transform.any_op
    }
    transform.yield %arg0, %outs#0, %outs#1, %outs#2 : !transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op
  }

  transform.named_sequence @print_init(%arg0: !transform.any_op {transform.readonly},
                                         %arg1: !transform.any_value {transform.readonly},
                                         %arg2: !transform.any_value {transform.readonly},
                                         %arg3: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %arg1, "output 0" : !transform.any_value
    transform.debug.emit_remark_at %arg3, "output producer" : !transform.any_op
    transform.debug.emit_remark_at %arg2, "all output" : !transform.any_value
    transform.yield
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    transform.foreach_match in %arg0 @match_init -> @print_init : (!transform.any_op) -> !transform.any_op
    transform.yield
  }


  func.func @payload(%f32: f32,
            %tf32: tensor<?xf32>,
            %tf32_2: tensor<?xf32>)
            attributes { transform.target_tag = "start_here" }  {
    %0 = linalg.fill ins(%f32: f32) outs(%tf32: tensor<?xf32>) -> tensor<?xf32>

    linalg.generic {
      indexing_maps = [affine_map<(d0) -> (d0)>, affine_map<(d0) -> (d0)>, affine_map<(d0) -> (d0)>],
      iterator_types = ["parallel"]
    } ins(%tf32: tensor<?xf32>) outs(%0, %tf32_2: tensor<?xf32>, tensor<?xf32>) {
    ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
      linalg.yield %arg0, %arg0 : f32, f32
    } -> (tensor<?xf32>, tensor<?xf32>)
    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_init(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) {
    %0:3 = transform.match.structured failures(suppress) %arg0 : (!transform.any_op) -> (!transform.any_value, !transform.any_value, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] : (!transform.any_op) -> !transform.any_value
      %2 = transform.match.structured.init %arg1[all] : (!transform.any_op) -> !transform.any_value
      %3 = transform.match.structured.init %arg1[0] : (!transform.any_op) -> !transform.any_op
      transform.match.structured.yield %1, %2, %3 : !transform.any_value, !transform.any_value, !transform.any_op
    }
    transform.yield %arg0, %0#0, %0#1, %0#2 : !transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op
  }
  transform.named_sequence @print_init(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.any_value {transform.readonly}, %arg2: !transform.any_value {transform.readonly}, %arg3: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %arg1, "output 0" : !transform.any_value
    transform.debug.emit_remark_at %arg3, "output producer" : !transform.any_op
    transform.debug.emit_remark_at %arg2, "all output" : !transform.any_value
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_init -> @print_init : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: f32, %arg1: tensor<?xf32>, %arg2: tensor<?xf32>) attributes {transform.target_tag = "start_here"} {
    %0 = linalg.fill ins(%arg0 : f32) outs(%arg1 : tensor<?xf32>) -> tensor<?xf32>
    %1:2 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel"]} ins(%arg1 : tensor<?xf32>) outs(%0, %arg2 : tensor<?xf32>, tensor<?xf32>) {
    ^bb0(%in: f32, %out: f32, %out_0: f32):
      linalg.yield %in, %in : f32, f32
    } -> (tensor<?xf32>, tensor<?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op), sym_name = "match_init"}> ({
  ^bb0(%arg13: !transform.any_op):
    %3:3 = "transform.match.structured"(%arg13) <{failure_propagation_mode = 2 : i32}> ({
    ^bb0(%arg14: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg14) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.init"(%arg14) <{is_all, raw_position_list = array<i64>}> : (!transform.any_op) -> !transform.any_value
      %6 = "transform.match.structured.init"(%arg14) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_op
      "transform.match.structured.yield"(%4, %5, %6) : (!transform.any_value, !transform.any_value, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.any_value, !transform.any_value, !transform.any_op)
    "transform.yield"(%arg13, %3#0, %3#1, %3#2) : (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.any_value, !transform.any_value, !transform.any_op) -> (), sym_name = "print_init"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.any_value, %arg11: !transform.any_value, %arg12: !transform.any_op):
    "transform.debug.emit_remark_at"(%arg10) <{message = "output 0"}> : (!transform.any_value) -> ()
    "transform.debug.emit_remark_at"(%arg12) <{message = "output producer"}> : (!transform.any_op) -> ()
    "transform.debug.emit_remark_at"(%arg11) <{message = "all output"}> : (!transform.any_value) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_init], matchers = [@match_init]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, tensor<?xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: tensor<?xf32>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1:2 = "linalg.generic"(%arg1, %0, %arg2) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 2>}> ({
    ^bb0(%arg3: f32, %arg4: f32, %arg5: f32):
      "linalg.yield"(%arg3, %arg3) : (f32, f32) -> ()
    }) : (tensor<?xf32>, tensor<?xf32>, tensor<?xf32>) -> (tensor<?xf32>, tensor<?xf32>)
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_init_cover_1 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>), sym_name = "match_bitwidth"}> ({
  ^bb0(%arg11: !transform.any_op):
    %3 = "transform.match.structured"(%arg11) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg12: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg12) <{raw_position_list = array<i64: 0>, is_inverted}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.elemental_bitwidth"(%4) : (!transform.any_value) -> !transform.param<i64>
      "transform.match.structured.yield"(%5) : (!transform.param<i64>) -> ()
    }) : (!transform.any_op) -> !transform.param<i64>
    "transform.yield"(%arg11, %3) : (!transform.any_op, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (), sym_name = "print_bitwidth"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg10, %arg9) <{message = "bitwidth:"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_bitwidth], matchers = [@match_bitwidth]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, index, tensor<?xindex>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1 = "linalg.fill"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "linalg.yield"(%arg4) : (index) -> ()
    }) : (index, tensor<?xindex>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_bitwidth(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.param<i64> {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[except(0)] : (!transform.any_op) -> !transform.any_value
      %2 = transform.match.structured.elemental_bitwidth %1 : (!transform.any_value) -> !transform.param<i64>
      transform.match.structured.yield %2 : !transform.param<i64>
    }
    transform.yield %arg0, %0 : !transform.any_op, !transform.param<i64>
  }
  transform.named_sequence @print_bitwidth(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg1, "bitwidth:" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_bitwidth -> @print_bitwidth : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>) attributes {transform.target_tag = "start_here"} {
    %0 = linalg.fill ins(%arg0 : f32) outs(%arg1 : tensor<?xf32>) -> tensor<?xf32>
    %1 = linalg.fill ins(%arg2 : index) outs(%arg3 : tensor<?xindex>) -> tensor<?xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>), sym_name = "match_bitwidth"}> ({
  ^bb0(%arg11: !transform.any_op):
    %3 = "transform.match.structured"(%arg11) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg12: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg12) <{is_inverted, raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.elemental_bitwidth"(%4) : (!transform.any_value) -> !transform.param<i64>
      "transform.match.structured.yield"(%5) : (!transform.param<i64>) -> ()
    }) : (!transform.any_op) -> !transform.param<i64>
    "transform.yield"(%arg11, %3) : (!transform.any_op, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (), sym_name = "print_bitwidth"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg10, %arg9) <{message = "bitwidth:"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_bitwidth], matchers = [@match_bitwidth]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, index, tensor<?xindex>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1 = "linalg.fill"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "linalg.yield"(%arg4) : (index) -> ()
    }) : (index, tensor<?xindex>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_init_cover_2 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>), sym_name = "match_bitwidth"}> ({
  ^bb0(%arg11: !transform.any_op):
    %3 = "transform.match.structured"(%arg11) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg12: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg12) <{raw_position_list = array<i64: 0>, permutation}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.elemental_bitwidth"(%4) : (!transform.any_value) -> !transform.param<i64>
      "transform.match.structured.yield"(%5) : (!transform.param<i64>) -> ()
    }) : (!transform.any_op) -> !transform.param<i64>
    "transform.yield"(%arg11, %3) : (!transform.any_op, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (), sym_name = "print_bitwidth"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg10, %arg9) <{message = "bitwidth:"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_bitwidth], matchers = [@match_bitwidth]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, index, tensor<?xindex>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1 = "linalg.fill"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "linalg.yield"(%arg4) : (index) -> ()
    }) : (index, tensor<?xindex>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_bitwidth(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.param<i64> {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] {permutation} : (!transform.any_op) -> !transform.any_value
      %2 = transform.match.structured.elemental_bitwidth %1 : (!transform.any_value) -> !transform.param<i64>
      transform.match.structured.yield %2 : !transform.param<i64>
    }
    transform.yield %arg0, %0 : !transform.any_op, !transform.param<i64>
  }
  transform.named_sequence @print_bitwidth(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg1, "bitwidth:" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_bitwidth -> @print_bitwidth : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>) attributes {transform.target_tag = "start_here"} {
    %0 = linalg.fill ins(%arg0 : f32) outs(%arg1 : tensor<?xf32>) -> tensor<?xf32>
    %1 = linalg.fill ins(%arg2 : index) outs(%arg3 : tensor<?xindex>) -> tensor<?xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>), sym_name = "match_bitwidth"}> ({
  ^bb0(%arg11: !transform.any_op):
    %3 = "transform.match.structured"(%arg11) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg12: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg12) <{permutation, raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.elemental_bitwidth"(%4) : (!transform.any_value) -> !transform.param<i64>
      "transform.match.structured.yield"(%5) : (!transform.param<i64>) -> ()
    }) : (!transform.any_op) -> !transform.param<i64>
    "transform.yield"(%arg11, %3) : (!transform.any_op, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (), sym_name = "print_bitwidth"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg10, %arg9) <{message = "bitwidth:"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_bitwidth], matchers = [@match_bitwidth]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, index, tensor<?xindex>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1 = "linalg.fill"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "linalg.yield"(%arg4) : (index) -> ()
    }) : (index, tensor<?xindex>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_init_cover_3 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>), sym_name = "match_bitwidth"}> ({
  ^bb0(%arg11: !transform.any_op):
    %3 = "transform.match.structured"(%arg11) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg12: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg12) <{raw_position_list = array<i64: 0>, projected_permutation}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.elemental_bitwidth"(%4) : (!transform.any_value) -> !transform.param<i64>
      "transform.match.structured.yield"(%5) : (!transform.param<i64>) -> ()
    }) : (!transform.any_op) -> !transform.param<i64>
    "transform.yield"(%arg11, %3) : (!transform.any_op, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (), sym_name = "print_bitwidth"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg10, %arg9) <{message = "bitwidth:"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_bitwidth], matchers = [@match_bitwidth]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, index, tensor<?xindex>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1 = "linalg.fill"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "linalg.yield"(%arg4) : (index) -> ()
    }) : (index, tensor<?xindex>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_bitwidth(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>) {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.param<i64> {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.init %arg1[0] {projected_permutation} : (!transform.any_op) -> !transform.any_value
      %2 = transform.match.structured.elemental_bitwidth %1 : (!transform.any_value) -> !transform.param<i64>
      transform.match.structured.yield %2 : !transform.param<i64>
    }
    transform.yield %arg0, %0 : !transform.any_op, !transform.param<i64>
  }
  transform.named_sequence @print_bitwidth(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg1, "bitwidth:" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_bitwidth -> @print_bitwidth : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>) attributes {transform.target_tag = "start_here"} {
    %0 = linalg.fill ins(%arg0 : f32) outs(%arg1 : tensor<?xf32>) -> tensor<?xf32>
    %1 = linalg.fill ins(%arg2 : index) outs(%arg3 : tensor<?xindex>) -> tensor<?xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>), sym_name = "match_bitwidth"}> ({
  ^bb0(%arg11: !transform.any_op):
    %3 = "transform.match.structured"(%arg11) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg12: !transform.any_op):
      %4 = "transform.match.structured.init"(%arg12) <{projected_permutation, raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %5 = "transform.match.structured.elemental_bitwidth"(%4) : (!transform.any_value) -> !transform.param<i64>
      "transform.match.structured.yield"(%5) : (!transform.param<i64>) -> ()
    }) : (!transform.any_op) -> !transform.param<i64>
    "transform.yield"(%arg11, %3) : (!transform.any_op, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (), sym_name = "print_bitwidth"}> ({
  ^bb0(%arg9: !transform.any_op, %arg10: !transform.param<i64>):
    "transform.debug.emit_param_as_remark"(%arg10, %arg9) <{message = "bitwidth:"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %2 = "transform.foreach_match"(%arg8) <{actions = [@print_bitwidth], matchers = [@match_bitwidth]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, index, tensor<?xindex>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: index, %arg3: tensor<?xindex>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (f32, tensor<?xf32>) -> tensor<?xf32>
    %1 = "linalg.fill"(%arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: index, %arg5: index):
      "linalg.yield"(%arg4) : (index) -> ()
    }) : (index, tensor<?xindex>) -> tensor<?xindex>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_init_variant5_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) {
    transform.match.structured %op : !transform.any_op {
    ^bb0(%s: !transform.any_op):
      "transform.match.structured.init"(%s) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> ()
      transform.match.structured.yield
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%arg0: !transform.any_op {transform.readonly}) {
    transform.match.structured %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.init %arg1[0] : !transform.any_op
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "m"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.init"(%arg1) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
