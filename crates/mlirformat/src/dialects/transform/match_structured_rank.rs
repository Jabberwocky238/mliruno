#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.rank`: Captures the rank of a structured operation as parameter
///
/// Produces a transform dialect parameter value associated with an integer
/// attribute containing the rank of the structured payload operation associated
/// with the operand handle.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operand is associated with exactly one structured payload
/// operation. Produces a silenceable failure otherwise.
#[mlir::op(
    "transform.match.structured.rank",
    format = "$operand_handle attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($rank), \"false\")",
    results(rank)
)]
pub struct MatchStructuredRankOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub rank: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_rank_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_rank(%arg0: !transform.any_op {transform.readonly})
      -> (!transform.param<i64>, !transform.any_op) {
    %0:2 = transform.match.structured failures(propagate) %arg0
         : (!transform.any_op) -> (!transform.param<i64>, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.rank %arg1 : (!transform.any_op) -> !transform.param<i64>
      transform.match.structured.yield %1, %arg1 : !transform.param<i64>, !transform.any_op
    }
    transform.yield %0#0, %0#1 : !transform.param<i64>, !transform.any_op
  }


  transform.named_sequence @print_rank(%arg0: !transform.param<i64> {transform.readonly},
                                       %arg2: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "rank" at %arg2 : !transform.param<i64>, !transform.any_op
    transform.yield
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %0 = transform.foreach_match in %arg0 @match_rank -> @print_rank : (!transform.any_op) -> !transform.any_op
    transform.yield
  }

  func.func @payload(%f32: f32,
            %twod: tensor<42x42xf32>)
            attributes { transform.target_tag = "start_here" } {
    %0 = tensor.empty() : tensor<42x42xf32>
    %1 = linalg.fill ins(%f32 : f32) outs(%0 : tensor<42x42xf32>) -> tensor<42x42xf32>
    linalg.matmul ins(%twod, %twod : tensor<42x42xf32>, tensor<42x42xf32>)
                  outs(%1 : tensor<42x42xf32>) -> tensor<42x42xf32>
    return
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_rank(%arg0: !transform.any_op {transform.readonly}) -> (!transform.param<i64>, !transform.any_op) {
    %0:2 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.rank %arg1 : (!transform.any_op) -> !transform.param<i64>
      transform.match.structured.yield %1, %arg1 : !transform.param<i64>, !transform.any_op
    }
    transform.yield %0#0, %0#1 : !transform.param<i64>, !transform.any_op
  }
  transform.named_sequence @print_rank(%arg0: !transform.param<i64> {transform.readonly}, %arg1: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "rank" at %arg1 : !transform.param<i64>, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_rank -> @print_rank : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: f32, %arg1: tensor<42x42xf32>) attributes {transform.target_tag = "start_here"} {
    %0 = tensor.empty() : tensor<42x42xf32>
    %1 = linalg.fill ins(%arg0 : f32) outs(%0 : tensor<42x42xf32>) -> tensor<42x42xf32>
    %2 = linalg.matmul ins(%arg1, %arg1 : tensor<42x42xf32>, tensor<42x42xf32>) outs(%1 : tensor<42x42xf32>) -> tensor<42x42xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d2, d1)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.param<i64>, !transform.any_op), sym_name = "match_rank"}> ({
  ^bb0(%arg10: !transform.any_op):
    %6:2 = "transform.match.structured"(%arg10) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg11: !transform.any_op):
      %7 = "transform.match.structured.rank"(%arg11) : (!transform.any_op) -> !transform.param<i64>
      "transform.match.structured.yield"(%7, %arg11) : (!transform.param<i64>, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.param<i64>, !transform.any_op)
    "transform.yield"(%6#0, %6#1) : (!transform.param<i64>, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.param<i64>, !transform.any_op) -> (), sym_name = "print_rank"}> ({
  ^bb0(%arg8: !transform.param<i64>, %arg9: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg8, %arg9) <{message = "rank"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg7: !transform.any_op):
    %5 = "transform.foreach_match"(%arg7) <{actions = [@print_rank], matchers = [@match_rank]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<42x42xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<42x42xf32>):
    %0 = "tensor.empty"() : () -> tensor<42x42xf32>
    %1 = "linalg.fill"(%arg0, %0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg5: f32, %arg6: f32):
      "linalg.yield"(%arg5) : (f32) -> ()
    }) : (f32, tensor<42x42xf32>) -> tensor<42x42xf32>
    %2 = "linalg.matmul"(%arg1, %arg1, %1) <{indexing_maps = [#map, #map1, #map2], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %3 = "arith.mulf"(%arg2, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.addf"(%arg4, %3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%4) : (f32) -> ()
    }) : (tensor<42x42xf32>, tensor<42x42xf32>, tensor<42x42xf32>) -> tensor<42x42xf32>
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
