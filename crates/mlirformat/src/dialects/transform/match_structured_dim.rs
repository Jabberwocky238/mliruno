#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.dim`: Checks if the dimensions of the structured op satisfy some criteria
///
/// Checks if the dimensions (loop ranges) of the structured payload op satisfy
/// the criteria specified as attributes. May capture the numeric value of the
/// dimension into a parameter that it returns.
///
///
///  The following dimension specifications are supported:
///
///   * `all`: all dimensions are checked and captured;
///   * list of integers: the listed dimensions are checked and captured;
///   * `except(` list of integers `)`: all dimensions except the
///     specified ones are checked and captured.
///
/// Negative indexes are interpreted by counting values from the last one
/// (similarly to Python). For example, `-1` means the last dimension and
/// `except(-1)` means all dimensions but the last. Indexes must be unique,
/// including after interpretation of negative ones.
///
/// Produces a silenceable failure in case of index overflow, including backward
/// counting.
///
///
/// The following mutually exclusive conditions are available as unit
/// attributes:
///
///   * `parallel`: the dimension corresponds to a parallel loop;
///   * `reduction`: the dimension corresponds to a reduction loop.
///
/// If the result type is specified, associates the parameter with the (static)
/// values of dimensions in the same order as listed and preserving the natural
/// order for `all` and `except`. Specifically, if `-1, -2` are specified, the
/// parameter will be associated with the value of the second-to-last dimension
/// followed by the last dimension. If the dimension is dynamic, the parameter
/// will contain a negative value corresponding to kDynamic in C++.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the specified dimensions satisfy the specified criteria,
/// produces a silenceable failure otherwise. Produces a definite failure if
/// the operand is not associated with a single payload op.
#[mlir::op(
    "transform.match.structured.dim",
    format = "$operand_handle `[`custom<TransformMatchDims>($raw_dim_list, $is_inverted, $is_all)`]` attr-dict `:` custom<SemiFunctionType>(type($operand_handle), type($result))",
    results(result)
)]
pub struct MatchStructuredDimOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    #[attr(dense = "i64")]
    pub raw_dim_list: Attribute<'a>,
    pub is_inverted: bool,
    pub is_all: bool,
    pub parallel: bool,
    pub reduction: bool,
    pub operand_handle_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_dim_accept_0 {
            input: r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    transform.match.structured.dim %arg1[all] : !transform.any_op
    transform.match.structured.dim %arg1[0] : !transform.any_op
    transform.match.structured.dim %arg1[0, 1, -2] : !transform.any_op
    transform.match.structured.dim %arg1[except(0)] : !transform.any_op
    transform.match.structured.dim %arg1[except(0, -1, 2)] : !transform.any_op

    transform.match.structured.yield
  }

  transform.match.structured %arg0 : !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    transform.match.structured.yield
  }
  transform.match.structured %arg0 : (!transform.any_op) -> !transform.any_op {
  ^bb1(%arg1: !transform.any_op):
    transform.match.structured.yield %arg1 : !transform.any_op
  }
  transform.match.structured %arg0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op) {
  ^bb1(%arg1: !transform.any_op):
    transform.match.structured.yield %arg1, %arg1 : !transform.any_op, !transform.any_op
  }

  transform.yield
}
"#,
            custom: r#"module {
  transform.sequence  failures(propagate) {
  ^bb0(%arg0: !transform.any_op):
    transform.match.structured %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.dim %arg1[all] : !transform.any_op
      transform.match.structured.dim %arg1[0] : !transform.any_op
      transform.match.structured.dim %arg1[0, 1, -2] : !transform.any_op
      transform.match.structured.dim %arg1[except(0)] : !transform.any_op
      transform.match.structured.dim %arg1[except(0, -1, 2)] : !transform.any_op
    }
    transform.match.structured %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
    }
    %0 = transform.match.structured %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    %1:2 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.yield %arg1, %arg1 : !transform.any_op, !transform.any_op
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.sequence"() <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 0, 0>}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg4: !transform.any_op):
      "transform.match.structured.dim"(%arg4) <{is_all, raw_dim_list = array<i64>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0, 1, -2>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0, -1, 2>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg3: !transform.any_op):
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    %0 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      "transform.match.structured.yield"(%arg2) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.yield"(%arg1, %arg1) : (!transform.any_op, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept match_structured_dim_cover_0 {
            input: r#""builtin.module"() ({
  "transform.sequence"() <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 0, 0>}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg4: !transform.any_op):
      "transform.match.structured.dim"(%arg4) <{is_all, raw_dim_list = array<i64>, parallel}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0, 1, -2>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0, -1, 2>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg3: !transform.any_op):
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    %0 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      "transform.match.structured.yield"(%arg2) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.yield"(%arg1, %arg1) : (!transform.any_op, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  transform.sequence  failures(propagate) {
  ^bb0(%arg0: !transform.any_op):
    transform.match.structured %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.dim %arg1[all] {parallel} : !transform.any_op
      transform.match.structured.dim %arg1[0] : !transform.any_op
      transform.match.structured.dim %arg1[0, 1, -2] : !transform.any_op
      transform.match.structured.dim %arg1[except(0)] : !transform.any_op
      transform.match.structured.dim %arg1[except(0, -1, 2)] : !transform.any_op
    }
    transform.match.structured %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
    }
    %0 = transform.match.structured %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    %1:2 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.yield %arg1, %arg1 : !transform.any_op, !transform.any_op
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.sequence"() <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 0, 0>}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg4: !transform.any_op):
      "transform.match.structured.dim"(%arg4) <{is_all, parallel, raw_dim_list = array<i64>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0, 1, -2>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0, -1, 2>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg3: !transform.any_op):
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    %0 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      "transform.match.structured.yield"(%arg2) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.yield"(%arg1, %arg1) : (!transform.any_op, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept match_structured_dim_cover_1 {
            input: r#""builtin.module"() ({
  "transform.sequence"() <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 0, 0>}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg4: !transform.any_op):
      "transform.match.structured.dim"(%arg4) <{is_all, raw_dim_list = array<i64>, reduction}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0, 1, -2>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0, -1, 2>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg3: !transform.any_op):
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    %0 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      "transform.match.structured.yield"(%arg2) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.yield"(%arg1, %arg1) : (!transform.any_op, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  transform.sequence  failures(propagate) {
  ^bb0(%arg0: !transform.any_op):
    transform.match.structured %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.dim %arg1[all] {reduction} : !transform.any_op
      transform.match.structured.dim %arg1[0] : !transform.any_op
      transform.match.structured.dim %arg1[0, 1, -2] : !transform.any_op
      transform.match.structured.dim %arg1[except(0)] : !transform.any_op
      transform.match.structured.dim %arg1[except(0, -1, 2)] : !transform.any_op
    }
    transform.match.structured %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
    }
    %0 = transform.match.structured %arg0 : (!transform.any_op) -> !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.yield %arg1 : !transform.any_op
    }
    %1:2 = transform.match.structured %arg0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op) {
    ^bb0(%arg1: !transform.any_op):
      transform.match.structured.yield %arg1, %arg1 : !transform.any_op, !transform.any_op
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.sequence"() <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 0, 0>}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg4: !transform.any_op):
      "transform.match.structured.dim"(%arg4) <{is_all, raw_dim_list = array<i64>, reduction}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0, 1, -2>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0, -1, 2>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg3: !transform.any_op):
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    %0 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      "transform.match.structured.yield"(%arg2) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.yield"(%arg1, %arg1) : (!transform.any_op, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify match_structured_dim_cover_2 {
            input: r#""builtin.module"() ({
  "transform.sequence"() <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 0, 0>}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg4: !transform.any_op):
      %rx = "transform.match.structured.dim"(%arg4) <{is_all, raw_dim_list = array<i64>}> : (!transform.any_op) -> (!transform.any_op)
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{raw_dim_list = array<i64: 0, 1, -2>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0>}> : (!transform.any_op) -> ()
      "transform.match.structured.dim"(%arg4) <{is_inverted, raw_dim_list = array<i64: 0, -1, 2>}> : (!transform.any_op) -> ()
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    "transform.match.structured"(%arg0) ({
    ^bb0(%arg3: !transform.any_op):
      "transform.match.structured.yield"() : () -> ()
    }) : (!transform.any_op) -> ()
    %0 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg2: !transform.any_op):
      "transform.match.structured.yield"(%arg2) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    %1:2 = "transform.match.structured"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "transform.match.structured.yield"(%arg1, %arg1) : (!transform.any_op, !transform.any_op) -> ()
    }) : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    "transform.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'transform.match.structured.dim' op result #0 must be TransformParamTypeInterface instance, but got '!transform.any_op'"#,
        }
    }
}
