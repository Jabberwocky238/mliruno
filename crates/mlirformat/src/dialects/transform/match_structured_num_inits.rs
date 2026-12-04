#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.num_inits`: Captures the number of init(outs) operands of a structuredoperation as parameter
///
/// Produces a transform dialect parameter value associated with an integer
/// attribute containing the number of init(outs) operands of the payload
/// operation associated with the operand handle.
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
    "transform.match.structured.num_inits",
    format = "$operand_handle attr-dict `:` functional-type($operand_handle, $result)",
    results(result)
)]
pub struct MatchStructuredNumInitsOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_num_inits_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_num_io(%arg0: !transform.any_op {transform.readonly})
      -> (!transform.param<i64>, !transform.param<i64>, !transform.any_op) {
    %0:3 = transform.match.structured failures(propagate) %arg0
         : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.num_inputs %arg1 : (!transform.any_op) -> !transform.param<i64>
      %2 = transform.match.structured.num_inits %arg1 : (!transform.any_op) -> !transform.param<i64>
      transform.match.structured.yield %1, %2, %arg1 : !transform.param<i64>, !transform.param<i64>, !transform.any_op
    }
    transform.yield %0#0, %0#1, %0#2 : !transform.param<i64>, !transform.param<i64>, !transform.any_op
  }


  transform.named_sequence @print_num_io(
      %arg0: !transform.param<i64> {transform.readonly},
      %arg1: !transform.param<i64> {transform.readonly},
      %arg2: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "inputs" at %arg2 : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %arg1, "outputs" at %arg2 : !transform.param<i64>, !transform.any_op
    transform.yield
  }


  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %0 = transform.foreach_match in %arg0 @match_num_io -> @print_num_io : (!transform.any_op) -> !transform.any_op
    transform.yield
  }

  func.func @payload(%f32: f32,
            %oned: tensor<?xf32>,
            %oned2: tensor<?xf32>,
            %twod: tensor<?x?xf32>)
            attributes { transform.target_tag = "start_here" }  {
    linalg.generic {
      indexing_maps = [affine_map<(d0, d1) -> (d0)>,
                       affine_map<(d0, d1) -> (d0 + d1)>,
                       affine_map<(d0, d1) -> (d1)>,
                       affine_map<(d0, d1) -> (d1, d0)>],
      iterator_types = ["parallel", "parallel"]
    } ins(%oned: tensor<?xf32>) outs(%oned, %oned2, %twod: tensor<?xf32>, tensor<?xf32>, tensor<?x?xf32>) {
    ^bb0(%arg0: f32, %arg1: f32, %arg2: f32, %arg3: f32):
      linalg.yield %arg0, %arg0, %arg0 : f32, f32, f32
    } -> (tensor<?xf32>, tensor<?xf32>, tensor<?x?xf32>)

    linalg.generic {
      indexing_maps = [affine_map<(d0, d1) -> (d0)>,
                       affine_map<(d0, d1) -> (d1, d0)>,
                       affine_map<(d0, d1) -> (d0 + d1)>,
                       affine_map<(d0, d1) -> (d1)>],
      iterator_types = ["parallel", "parallel"]
    } ins(%oned, %twod: tensor<?xf32>, tensor<?x?xf32>) outs(%oned, %oned2: tensor<?xf32>, tensor<?xf32>) {
    ^bb0(%arg0: f32, %arg1: f32, %arg2: f32, %arg3: f32):
      linalg.yield %arg0, %arg0 : f32, f32
    } -> (tensor<?xf32>, tensor<?xf32>)
    return
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d0 + d1)>
#map2 = affine_map<(d0, d1) -> (d1)>
#map3 = affine_map<(d0, d1) -> (d1, d0)>
module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_num_io(%arg0: !transform.any_op {transform.readonly}) -> (!transform.param<i64>, !transform.param<i64>, !transform.any_op) {
    %0:3 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.num_inputs %arg1 : (!transform.any_op) -> !transform.param<i64>
      %2 = transform.match.structured.num_inits %arg1 : (!transform.any_op) -> !transform.param<i64>
      transform.match.structured.yield %1, %2, %arg1 : !transform.param<i64>, !transform.param<i64>, !transform.any_op
    }
    transform.yield %0#0, %0#1, %0#2 : !transform.param<i64>, !transform.param<i64>, !transform.any_op
  }
  transform.named_sequence @print_num_io(%arg0: !transform.param<i64> {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}, %arg2: !transform.any_op {transform.readonly}) {
    transform.debug.emit_param_as_remark %arg0, "inputs" at %arg2 : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %arg1, "outputs" at %arg2 : !transform.param<i64>, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_num_io -> @print_num_io : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
  func.func @payload(%arg0: f32, %arg1: tensor<?xf32>, %arg2: tensor<?xf32>, %arg3: tensor<?x?xf32>) attributes {transform.target_tag = "start_here"} {
    %0:3 = linalg.generic {indexing_maps = [#map, #map1, #map2, #map3], iterator_types = ["parallel", "parallel"]} ins(%arg1 : tensor<?xf32>) outs(%arg1, %arg2, %arg3 : tensor<?xf32>, tensor<?xf32>, tensor<?x?xf32>) {
    ^bb0(%in: f32, %out: f32, %out_0: f32, %out_1: f32):
      linalg.yield %in, %in, %in : f32, f32, f32
    } -> (tensor<?xf32>, tensor<?xf32>, tensor<?x?xf32>)
    %1:2 = linalg.generic {indexing_maps = [#map, #map3, #map1, #map2], iterator_types = ["parallel", "parallel"]} ins(%arg1, %arg3 : tensor<?xf32>, tensor<?x?xf32>) outs(%arg1, %arg2 : tensor<?xf32>, tensor<?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32, %out_1: f32):
      linalg.yield %in, %in : f32, f32
    } -> (tensor<?xf32>, tensor<?xf32>)
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0)>
#map1 = affine_map<(d0, d1) -> (d0 + d1)>
#map2 = affine_map<(d0, d1) -> (d1)>
#map3 = affine_map<(d0, d1) -> (d1, d0)>
"builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.any_op), sym_name = "match_num_io"}> ({
  ^bb0(%arg16: !transform.any_op):
    %3:3 = "transform.match.structured"(%arg16) <{failure_propagation_mode = 1 : i32}> ({
    ^bb0(%arg17: !transform.any_op):
      %4 = "transform.match.structured.num_inputs"(%arg17) : (!transform.any_op) -> !transform.param<i64>
      %5 = "transform.match.structured.num_inits"(%arg17) : (!transform.any_op) -> !transform.param<i64>
      "transform.match.structured.yield"(%4, %5, %arg17) : (!transform.param<i64>, !transform.param<i64>, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.any_op)
    "transform.yield"(%3#0, %3#1, %3#2) : (!transform.param<i64>, !transform.param<i64>, !transform.any_op) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}, {transform.readonly}], function_type = (!transform.param<i64>, !transform.param<i64>, !transform.any_op) -> (), sym_name = "print_num_io"}> ({
  ^bb0(%arg13: !transform.param<i64>, %arg14: !transform.param<i64>, %arg15: !transform.any_op):
    "transform.debug.emit_param_as_remark"(%arg13, %arg15) <{message = "inputs"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.debug.emit_param_as_remark"(%arg14, %arg15) <{message = "outputs"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg12: !transform.any_op):
    %2 = "transform.foreach_match"(%arg12) <{actions = [@print_num_io], matchers = [@match_num_io]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, tensor<?xf32>, tensor<?xf32>, tensor<?x?xf32>) -> (), sym_name = "payload"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<?xf32>, %arg2: tensor<?xf32>, %arg3: tensor<?x?xf32>):
    %0:3 = "linalg.generic"(%arg1, %arg1, %arg2, %arg3) <{indexing_maps = [#map, #map1, #map2, #map3], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 1, 3>}> ({
    ^bb0(%arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32):
      "linalg.yield"(%arg8, %arg8, %arg8) : (f32, f32, f32) -> ()
    }) : (tensor<?xf32>, tensor<?xf32>, tensor<?xf32>, tensor<?x?xf32>) -> (tensor<?xf32>, tensor<?xf32>, tensor<?x?xf32>)
    %1:2 = "linalg.generic"(%arg1, %arg3, %arg1, %arg2) <{indexing_maps = [#map, #map3, #map1, #map2], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 2>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32):
      "linalg.yield"(%arg4, %arg4) : (f32, f32) -> ()
    }) : (tensor<?xf32>, tensor<?x?xf32>, tensor<?xf32>, tensor<?xf32>) -> (tensor<?xf32>, tensor<?xf32>)
    "func.return"() : () -> ()
  }) {transform.target_tag = "start_here"} : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
