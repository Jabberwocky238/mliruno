#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured`: Matches a structured (linalg) operation with additional conditions
///
/// Checks if the payload operation associated with the operand handle is a
/// structured operation, that is, an operation that implements
/// `LinalgOpInterface`, and that all conditions listed in the body of this
/// operation are satisfied. Produces a silenceable failure if the payload
/// operation is not structured.
///
/// The transform operations nested in the body region are applied one by one.
/// If any of them produces a failure, silenceable or definite, the following
/// operations are not applied. If the failure propagation mode is "propagate",
/// silenceable failures are forwarded as the result of this operation. If it is
/// "suppress", they are ignored and this operation immediately succeeds.
/// Definite failures are always propagated immediately.
///
/// In case of success, the transform values produced by this operation are
/// associated with the same payload as the operands of the block terminator. If
/// any of the nested operations produced a silenceable failure, regardless of
/// the failure propagation mode, the transform values produced by this
/// operation that correspond to the already defined terminator operands are
/// associated with the same payload as the already defined terminator operands.
/// Other values produced by this operation are associated with empty payloads.
///
/// If the failure propagation mode is not specified, it is considered
/// "propagate" by default. The "suppress" mode can be used to specify optional
/// matches.
///
/// #### Return modes
///
/// This operation only reads all operand handles and produces all resulting
/// handles. It succeeds in "propagate" mode if the payload operation is a
/// structured operation and if all the nested operations succeed. It succeeds
/// in "suppress" mode as long as the operand handle is associated with exactly
/// one payload operation. It produces a definite failure when the handle is
/// not associated with exactly one payload operation.
#[mlir::op(
    "transform.match.structured",
    format = "(`failures` `(` $failure_propagation_mode^ `)`)?$current `:` custom<SemiFunctionType>(type($current), type($outputs))attr-dict-with-keyword $body_region",
    results(outputs),
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = MatchStructuredYieldOp
    )
)]
pub struct MatchStructuredOp<'a> {
    #[slot(current_ty)]
    pub current: ValueId,
    #[attr(int = "i32")]
    pub failure_propagation_mode: Option<FailurePropagationMode>,
    pub body_region: RegionId,
    pub current_ty: Type<'a>,
    pub outputs: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_structured_accept_0 {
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
    }
}
