#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.body`: Checks if the body of the structured op satisfies some criteria
///
/// Checks if the body of the structured payload op satisfies one of the
/// following mutually exclusive criteria specified by attributes:
///
///   * `reduction_position`: the body of the structured payload op implements
///     a reduction of the `n`-th operand (`n` is the value of the attribute)
///     using a single combiner operation;
///
///   * `passthrough`: the body of the structured payload op only forwards
///     inputs to the outputs (copy or broadcast).
///
///   * `elementwise`: the body of the structured payload op represents an
///     elementwise operation.
///
///   * `contraction`: the body of the structured payload op is a contraction
///     of the form `<red>(<elem>(bbarg0, bbarg1), bbarg2)` where `<elem>` and
///     `<red>` are binary operations whose names are specified in the attribute
///     and operands can be permuted and optionally forwarded through a chain of
///     unary side effect-free operations.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operation body satisfies the specified criteria, produces a
/// silenceable failure otherwise. Produces a definite failure if the operand is
/// not associated with a single payload op.
#[mlir::op("transform.match.structured.body", format = "$operand_handle attr-dict `:` type($operand_handle)")]
pub struct MatchStructuredBodyOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub reduction_position: Option<Attribute<'a>>,
    pub passthrough: bool,
    pub elementwise: bool,
    pub contraction: Option<Attribute<'a>>,
    pub operand_handle_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_body_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @print_passthrough(%arg0: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %arg0, "passthrough" : !transform.any_op
    transform.yield
  }

  transform.named_sequence @match_structured_body_passthrough(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.body %arg1 { passthrough } : !transform.any_op
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    transform.foreach_match in %arg0
        @match_structured_body_passthrough -> @print_passthrough
        : (!transform.any_op) -> !transform.any_op
    transform.yield
  }

  func.func @payload(%in: tensor<2xf32>, %out: tensor<2xf32>) attributes { transform.target_tag = "start_here" } {
    linalg.generic {
      indexing_maps = [affine_map<(d0) -> (d0)>, affine_map<(d0) -> (d0)>],
      iterator_types = ["parallel"]
    } ins(%in : tensor<2xf32>) outs(%out : tensor<2xf32>) {
    ^bb0(%arg0: f32, %arg1: f32):
      linalg.yield %arg0 : f32
    } -> tensor<2xf32>

    linalg.generic {
      indexing_maps = [affine_map<(d0) -> (d0)>, affine_map<(d0) -> (d0)>],
      iterator_types = ["parallel"]
    } ins(%in : tensor<2xf32>) outs(%out : tensor<2xf32>) {
    ^bb0(%arg0: f32, %arg1: f32):
      %0 = arith.mulf %arg0, %arg1 : f32
      linalg.yield %0 : f32
    } -> tensor<2xf32>

    linalg.copy ins(%in : tensor<2xf32>) outs(%out : tensor<2xf32>) -> tensor<2xf32>

    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
module attributes {transform.with_named_sequence} {
  transform.named_sequence @print_passthrough(%arg0: !transform.any_op {transform.readonly}) {
    transform.debug.emit_remark_at %arg0, "passthrough" : !transform.any_op
    transform.yield 
  }
  transform.named_sequence @match_structured_body_passthrough(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.body %arg1 {passthrough} : !transform.any_op
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_structured_body_passthrough -> @print_passthrough : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: tensor<2xf32>, %arg1: tensor<2xf32>) attributes {transform.target_tag = "start_here"} {
    %0 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg0 : tensor<2xf32>) outs(%arg1 : tensor<2xf32>) {
    ^bb0(%in: f32, %out: f32):
      linalg.yield %in : f32
    } -> tensor<2xf32>
    %1 = linalg.generic {indexing_maps = [#map, #map], iterator_types = ["parallel"]} ins(%arg0 : tensor<2xf32>) outs(%arg1 : tensor<2xf32>) {
    ^bb0(%in: f32, %out: f32):
      %3 = arith.mulf %in, %out : f32
      linalg.yield %3 : f32
    } -> tensor<2xf32>
    %2 = linalg.copy ins(%arg0 : tensor<2xf32>) outs(%arg1 : tensor<2xf32>) -> tensor<2xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "print_passthrough"}> ({
  ^bb0(%arg11: !transform.any_op):
    "transform.debug.emit_remark_at"(%arg11) <{message = "passthrough"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "match_structured_body_passthrough"}> ({
  ^bb0(%arg9: !transform.any_op):
    %5 = "transform.match.structured"(%arg9) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg10: !transform.any_op):
      "transform.match.structured.body"(%arg10) <{passthrough}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"(%arg10) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"(%5) : (!transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg8: !transform.any_op):
    %4 = "transform.foreach_match"(%arg8) <{actions = [@print_passthrough], matchers = [@match_structured_body_passthrough]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2xf32>, tensor<2xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: tensor<2xf32>, %arg1: tensor<2xf32>):
    %0 = "linalg.generic"(%arg0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32, %arg7: f32):
      "linalg.yield"(%arg6) : (f32) -> ()
    }) : (tensor<2xf32>, tensor<2xf32>) -> tensor<2xf32>
    %1 = "linalg.generic"(%arg0, %arg1) <{indexing_maps = [#map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32):
      %3 = "arith.mulf"(%arg4, %arg5) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (tensor<2xf32>, tensor<2xf32>) -> tensor<2xf32>
    %2 = "linalg.copy"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (tensor<2xf32>, tensor<2xf32>) -> tensor<2xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
