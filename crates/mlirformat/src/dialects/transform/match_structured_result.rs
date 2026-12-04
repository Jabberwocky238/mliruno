#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.result`: Captures the result of a structured payload operation in an op or value handle
///
/// Produces a transform dialect value handle associated with the payload value
/// defined as a result of the payload operation associated with the operand
/// handle, or an operation handle to an operation using the produced result
/// with additional constraints specified by the attributes as follows.
///
///   * If `any` is specified, binds the resulting handle to any operation using
///     the result and succeeds.
///   * If `single` is specified, binds the resulting handle to the only
///     operation using the result or fails if there is more than one (or no)
///     such operation.
///
/// The number of the result is specified as `position` attribute. It may take
/// positive and negative values. Negative values are interpreted as counting
/// results from backwards, e.g., `-1` means the last result and `-2` means the
/// second-to-last result. In any case, the position must be in bounds for the
/// given payload operation. A silenceable failure is produced for out-of-bounds
/// positions.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the position is in bounds and if the user operation could be
/// found when requested. Produces a silenceable failure otherwise.
#[mlir::op(
    "transform.match.structured.result",
    format = "$operand_handle `[` $position `]` (`any` $any^)? (`single` $single^)?attr-dict `:` functional-type($operand_handle, $result)",
    results(result)
)]
pub struct MatchStructuredResultOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(int = "i64")]
    pub position: Attribute<'a>,
    pub any: bool,
    pub single: bool,
    pub operand_handle_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_result_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @_match_matmul_like(
      %entry: !transform.any_op {transform.readonly},
      %rank: !transform.param<i64> {transform.readonly})
      -> (!transform.any_op, !transform.any_op, !transform.param<i64>,
          !transform.type, !transform.type, !transform.type,
          !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %c2 = transform.param.constant 2 : i64 -> !transform.param<i64>
    %capture:9 = transform.match.structured %entry : (!transform.any_op)
        -> (!transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type,
            !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%struct: !transform.any_op):
      %op_rank = transform.match.structured.rank %struct : (!transform.any_op) -> !transform.param<i64>
      %dims = transform.match.structured.dim %struct[all] : (!transform.any_op) -> !transform.param<i64>
      %n_inputs = transform.match.structured.num_inputs %struct : (!transform.any_op) -> !transform.param<i64>
      %lhs = transform.match.structured.input %struct[0] : (!transform.any_op) -> !transform.any_value
      %rhs = transform.match.structured.input %struct[1] : (!transform.any_op) -> !transform.any_value
      %res = transform.match.structured.result %struct[0] : (!transform.any_op) -> !transform.any_value
      %lhs_type = transform.get_type elemental %lhs : (!transform.any_value) -> !transform.type
      %rhs_type = transform.get_type elemental %rhs : (!transform.any_value) -> !transform.type
      %res_type = transform.get_type elemental %res : (!transform.any_value) -> !transform.type
      %init = transform.match.structured.init %struct[0] : (!transform.any_op) -> !transform.any_op
      %dim_kinds:4 = transform.match.structured.classify_contraction_dims %struct
        : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      transform.match.structured.yield %init, %dims, %lhs_type, %rhs_type, %res_type, %dim_kinds#0, %dim_kinds#1, %dim_kinds#2, %dim_kinds#3
          : !transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type,
            !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.yield %capture#0, %entry, %capture#1, %capture#2, %capture#3, %capture#4, 
                    %capture#5, %capture#6, %capture#7, %capture#8
        : !transform.any_op, !transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type,
          !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @_match_matmul_like(%arg0: !transform.any_op {transform.readonly}, %arg1: !transform.param<i64> {transform.readonly}) -> (!transform.any_op, !transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    %0 = transform.param.constant 2 : i64 -> !transform.param<i64>
    %1:9 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) {
    ^bb0(%arg2: !transform.any_op):
      %2 = transform.match.structured.rank %arg2 : (!transform.any_op) -> !transform.param<i64>
      %3 = transform.match.structured.dim %arg2[all] : (!transform.any_op) -> !transform.param<i64>
      %4 = transform.match.structured.num_inputs %arg2 : (!transform.any_op) -> !transform.param<i64>
      %5 = transform.match.structured.input %arg2[0] : (!transform.any_op) -> !transform.any_value
      %6 = transform.match.structured.input %arg2[1] : (!transform.any_op) -> !transform.any_value
      %7 = transform.match.structured.result %arg2[0] : (!transform.any_op) -> !transform.any_value
      %8 = transform.get_type elemental %5 : (!transform.any_value) -> !transform.type
      %9 = transform.get_type elemental %6 : (!transform.any_value) -> !transform.type
      %10 = transform.get_type elemental %7 : (!transform.any_value) -> !transform.type
      %11 = transform.match.structured.init %arg2[0] : (!transform.any_op) -> !transform.any_op
      %batch, %m, %n, %k = transform.match.structured.classify_contraction_dims %arg2 : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      transform.match.structured.yield %11, %3, %8, %9, %10, %batch, %m, %n, %k : !transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
    }
    transform.yield %1#0, %arg0, %1#1, %1#2, %1#3, %1#4, %1#5, %1#6, %1#7, %1#8 : !transform.any_op, !transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}, {transform.readonly}], function_type = (!transform.any_op, !transform.param<i64>) -> (!transform.any_op, !transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>), sym_name = "_match_matmul_like"}> ({
  ^bb0(%arg0: !transform.any_op, %arg1: !transform.param<i64>):
    %0 = "transform.param.constant"() <{value = 2 : i64}> : () -> !transform.param<i64>
    %1:9 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      %2 = "transform.match.structured.rank"(%arg2) : (!transform.any_op) -> !transform.param<i64>
      %3 = "transform.match.structured.dim"(%arg2) <{is_all, raw_dim_list = array<i64>}> : (!transform.any_op) -> !transform.param<i64>
      %4 = "transform.match.structured.num_inputs"(%arg2) : (!transform.any_op) -> !transform.param<i64>
      %5 = "transform.match.structured.input"(%arg2) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_value
      %6 = "transform.match.structured.input"(%arg2) <{raw_position_list = array<i64: 1>}> : (!transform.any_op) -> !transform.any_value
      %7 = "transform.match.structured.result"(%arg2) <{position = 0 : i64}> : (!transform.any_op) -> !transform.any_value
      %8 = "transform.get_type"(%5) <{elemental}> : (!transform.any_value) -> !transform.type
      %9 = "transform.get_type"(%6) <{elemental}> : (!transform.any_value) -> !transform.type
      %10 = "transform.get_type"(%7) <{elemental}> : (!transform.any_value) -> !transform.type
      %11 = "transform.match.structured.init"(%arg2) <{raw_position_list = array<i64: 0>}> : (!transform.any_op) -> !transform.any_op
      %12:4 = "transform.match.structured.classify_contraction_dims"(%arg2) : (!transform.any_op) -> (!transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
      "transform.match.structured.yield"(%11, %3, %8, %9, %10, %12#0, %12#1, %12#2, %12#3) : (!transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
    }) : (!transform.any_op) -> (!transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>)
    "transform.yield"(%1#0, %arg0, %1#1, %1#2, %1#3, %1#4, %1#5, %1#6, %1#7, %1#8) : (!transform.any_op, !transform.any_op, !transform.param<i64>, !transform.type, !transform.type, !transform.type, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>, !transform.param<i64>) -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_result_variant_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %op : (!transform.any_op) -> !transform.any_op {
    ^bb0(%s: !transform.any_op):
      %r = transform.match.structured.result %s[0] {any} : (!transform.any_op) -> !transform.any_op
      transform.match.structured.yield %r : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.result %arg1[0] any : (!transform.any_op) -> !transform.any_op
      transform.match.structured.yield %1 : !transform.any_op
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
      %1 = "transform.match.structured.result"(%arg1) <{any, position = 0 : i64}> : (!transform.any_op) -> !transform.any_op
      "transform.match.structured.yield"(%1) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"(%0) : (!transform.any_op) -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept match_structured_result_variant2_hand_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%op: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %op : (!transform.any_op) -> !transform.any_op {
    ^bb0(%s: !transform.any_op):
      %r = transform.match.structured.result %s[0] {single} : (!transform.any_op) -> !transform.any_op
      transform.match.structured.yield %r : !transform.any_op
    }
    transform.yield %0 : !transform.any_op
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @m(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    %0 = transform.match.structured failures(propagate) %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.match.structured.result %arg1[0] single : (!transform.any_op) -> !transform.any_op
      transform.match.structured.yield %1 : !transform.any_op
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
      %1 = "transform.match.structured.result"(%arg1) <{position = 0 : i64, single}> : (!transform.any_op) -> !transform.any_op
      "transform.match.structured.yield"(%1) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"(%0) : (!transform.any_op) -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
