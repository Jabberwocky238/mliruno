#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.elemental_bitwidth`: Captures the bitwidth of the value's elemental type as a parameter
///
/// Produces a transform dialect parameter associated with the bitwidth of the
/// elemental type of the payload value passed as the operand.
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operand is associated with exactly one payload value of
/// `ShapedType`. Produces a silenceable failure otherwise.
#[mlir::op(
    "transform.match.structured.elemental_bitwidth",
    format = "$operand_handle attr-dict `:` functional-type($operand_handle, $result)",
    results(result)
)]
pub struct MatchStructuredElementalBitwidthOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_elemental_bitwidth_upstream {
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
    }
}
