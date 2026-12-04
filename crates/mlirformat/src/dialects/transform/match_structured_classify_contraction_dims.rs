#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.classify_contraction_dims`: Checks if an operation has contraction-like dimensions and returns them
///
/// Checks if the structured payload op has contraction-like dimensions as
/// follows:
///
///   C(batch, m, n) += A(batch, m, k) * B(batch, k, n)
///
/// That is:
///
///   - 'batch' are parallel dimensions used in inputs and result;
///   - 'm' are parallel dimensions used in the LHS and result;
///   - 'n' are parallel dimensions used in rhe RHS and result;
///   - 'k' are reduction dimensions present only in LHS and RHS.
///
/// Note that this doesn't check the operation in the body.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operation has the contraction-like dimensions, produces a
/// silenceable failure otherwise.
#[mlir::op(
    "transform.match.structured.classify_contraction_dims",
    format = "$operand_handle attr-dict `:` functional-type($operand_handle, $batch $m $n $k)",
    results(
        batch,
        m,
        n,
        k
    )
)]
pub struct MatchStructuredClassifyContractionDimsOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub batch: Type<'a>,
    pub m: Type<'a>,
    pub n: Type<'a>,
    pub k: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_classify_contraction_dims_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @match_contraction(%arg0: !transform.any_op {transform.readonly})
    -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %1:4 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%struct: !transform.any_op):
      transform.match.structured.body %struct { contraction = ["arith.mulf", "arith.addf"] } : !transform.any_op
      %0:4 = transform.match.structured.classify_contraction_dims %struct
        : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      transform.match.structured.yield %0#0, %0#1, %0#2, %0#3
        : !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.yield %arg0, %1#0, %1#1, %1#2, %1#3 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }

  transform.named_sequence @print_contraction(
      %op: !transform.any_op {transform.readonly},
      %batch: !transform.param<i64> {transform.readonly},
      %m: !transform.param<i64> {transform.readonly},
      %n: !transform.param<i64> {transform.readonly},
      %k: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_remark_at %op, "contraction" : !transform.any_op
    transform.debug.emit_param_as_remark %batch, "batch dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %m, "m dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %n, "n dims" at %op : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %k, "k dims" at %op : !transform.param<i64>, !transform.any_op
    transform.yield
  }

  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %3 = transform.foreach_match in %arg0 @match_contraction -> @print_contraction : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @match_contraction(%arg0: !transform.any_op {transform.readonly}) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %0:4 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.body %arg1 {contraction = ["arith.mulf", "arith.addf"]} : !transform.any_op
      %batch, %m, %n, %k = transform.match.structured.classify_contraction_dims %arg1 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      transform.match.structured.yield %batch, %m, %n, %k : !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.yield %arg0, %0#0, %0#1, %0#2, %0#3 : !transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }
  transform.named_sequence @print_contraction(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}, %arg2: !transform.param<i64> {transform.readonly}, %arg3: !transform.param<i64> {transform.readonly}, %arg4: !transform.param<i64> {transform.readonly}) {
    transform.debug.emit_remark_at %arg0, "contraction" : !transform.any_op
    transform.debug.emit_param_as_remark %arg1, "batch dims" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %arg2, "m dims" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %arg3, "n dims" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.debug.emit_param_as_remark %arg4, "k dims" at %arg0 : !transform.param<i64>, !transform.any_op
    transform.yield 
  }
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.consumed}) {
    %updated_root = transform.foreach_match in %arg0 
        @match_contraction -> @print_contraction : (!transform.any_op) -> !transform.any_op
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>), sym_name = "match_contraction"}> ({
  ^bb0(%arg6: !transform.any_op):
    %1:4 = "transform.match.structured"(%arg6) ({
    ^bb0(%arg7: !transform.any_op):
      "transform.match.structured.body"(%arg7) <{contraction = ["arith.mulf", "arith.addf"]}> : (!transform.any_op) -> ()
      %2:4 = "transform.match.structured.classify_contraction_dims"(%arg7) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      "transform.match.structured.yield"(%2#0, %2#1, %2#2, %2#3) : (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
    }) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    "transform.yield"(%arg6, %1#0, %1#1, %1#2, %1#3) : (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> (), sym_name = "print_contraction"}> ({
  ^bb0(%arg1: !transform.any_op, %arg2: !transform.param<i64>, %arg3: !transform.param<i64>, %arg4: !transform.param<i64>, %arg5: !transform.param<i64>):
    "transform.debug.emit_remark_at"(%arg1) <{message = "contraction"}> : (!transform.any_op) -> ()
    "transform.debug.emit_param_as_remark"(%arg2, %arg1) <{message = "batch dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.debug.emit_param_as_remark"(%arg3, %arg1) <{message = "m dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.debug.emit_param_as_remark"(%arg4, %arg1) <{message = "n dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.debug.emit_param_as_remark"(%arg5, %arg1) <{message = "k dims"}> : (!transform.param<i64>, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.consumed}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.foreach_match"(%arg0) <{actions = [@print_contraction], matchers = [@match_contraction]}> : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
