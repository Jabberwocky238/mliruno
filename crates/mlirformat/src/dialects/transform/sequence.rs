#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.sequence`: Contains a sequence of other transform ops to apply
///
/// The transformations indicated by the sequence are applied in order of their
/// appearance. Each value produced by a transformation within the sequence
/// corresponds to a group of operations or values in the payload IR, or to a
/// group of parameters, depending on the type of the value. The behavior of the
/// operation when a nested transformation produces a silenceable error is
/// controlled by the `failure_propagation_mode` attribute. When set to
/// `propagate`, the failure of any nested transformation in the sequence
/// implies immediate failure of the entire sequence with a silenceable error,
/// and no further transformation is attempted. When set to `suppress`,
/// silenceable errors in nested operations are ignored and further
/// transformations are applied. Beware that even silenceable errors may leave
/// the payload IR in a state unsuitable for further transformations. It is the
/// responsibility of the caller to ensure the following transformations are
/// robust enough when errors are suppressed. Definite errors reported by nested
/// transformations abort the sequence regardless of the propagation mode. The
/// set of modes may be extended in the future, e.g., to collect silenceable
/// errors and report them after attempting all transformations in the sequence.
///
/// The entry block of this operation has a single argument that maps to either
/// the operand if provided or the top-level container operation of the payload
/// IR, typically the root operation of the pass interpreting the transform
/// dialect. Operand omission is only allowed for sequences not contained in
/// another sequence.
///
/// The type of the block argument must match the type of the operand. If the
/// sequence is a top-level transform (without an operand), it can be used for
/// matching operations if the specified type within the top-level container
/// payload IR (including the container op itself). E.g.:
///
/// ```mlir
/// transform.sequence failures(propagate) {
/// ^bb1(%arg1: !transform.any_op):
///   // %arg1 is mapped to the top-level container of the payload IR, which is
///   // typically a module
/// }
///
/// transform.sequence failures(propagate) {
/// ^bb1(%arg1: !transform.op<"func.func>"):
///   // %arg1 is mapped to all "func.func" ops within and including the
///   // top-level container of the payload IR. Nested operations that have the
///   // specified op type are not included.
/// }
/// ```
///
/// The body of the sequence terminates with an implicit or explicit
/// `transform.yield` op. The operands of the terminator are returned as the
/// results of the sequence op.
#[mlir::op(
    "transform.sequence",
    default_dialect = "transform",
    format = "custom<SequenceOpOperands>($root, type($root), $extra_bindings, type($extra_bindings)) (`->` type($results)^)? `failures` `(` $failure_propagation_mode `)` attr-dict-with-keyword $body",
    results(results),
    traits(
        AttrSizedOperandSegments,
        PossibleTopLevelTransformOpTrait,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    effects(custom),
    ods("failure_propagation_mode" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            1,
            2
        ])
    })
)]
pub struct SequenceOp<'a> {
    #[slot(root_ty)]
    pub root: Vec<ValueId>,
    #[slot(extra_bindings_ty)]
    pub extra_bindings: Vec<ValueId>,
    #[attr(int = "i32")]
    pub failure_propagation_mode: FailurePropagationMode,
    pub body: RegionId,
    pub root_ty: Vec<Type<'a>>,
    pub extra_bindings_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sequence_accept_0 {
            input: r#"transform.sequence failures(propagate) {
^bb0(%arg0: !transform.any_op):
  transform.structured.vectorize %arg0 vector_sizes [] : !transform.any_op

}
"#,
            custom: r#"module {
  transform.sequence  failures(propagate) {
  ^bb0(%arg0: !transform.any_op):
    transform.structured.vectorize %arg0 : !transform.any_op
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.sequence"() <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 0, 0>}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.structured.vectorize"(%arg0) <{scalable_sizes = array<i1>, static_vector_sizes = array<i64>}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sequence_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.debug.emit_remark_at %arg0, "outer" : !transform.any_op
    transform.sequence %arg0 : !transform.any_op failures(propagate) attributes {transform.target_tag="transform"} {
    ^bb1(%arg1: !transform.any_op):
      transform.debug.emit_remark_at %arg1, "inner" : !transform.any_op
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.debug.emit_remark_at %arg0, "outer" : !transform.any_op
    transform.sequence %arg0 : !transform.any_op failures(propagate) attributes {transform.target_tag = "transform"} {
    ^bb0(%arg1: !transform.any_op):
      transform.debug.emit_remark_at %arg1, "inner" : !transform.any_op
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.debug.emit_remark_at"(%arg0) <{message = "outer"}> : (!transform.any_op) -> ()
    "transform.sequence"(%arg0) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
    ^bb0(%arg1: !transform.any_op):
      "transform.debug.emit_remark_at"(%arg1) <{message = "inner"}> : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) {transform.target_tag = "transform"} : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept sequence_accept_2 {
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
        accept sequence_cover_0 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(
      %arg0: !transform.any_op, %arg1: !transform.any_op,
      %arg2: !transform.any_op) {
    transform.sequence %arg0, %arg1, %arg2 : !transform.any_op, !transform.any_op, !transform.any_op failures(propagate) {
    ^bb0(%arg3: !transform.any_op, %arg4: !transform.any_op, %arg5: !transform.any_op):
      transform.debug.emit_remark_at %arg4, "first extra" : !transform.any_op
      transform.debug.emit_remark_at %arg5, "second extra" : !transform.any_op
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op, %arg1: !transform.any_op, %arg2: !transform.any_op) {
    transform.sequence %arg0, %arg1, %arg2 : (!transform.any_op, !transform.any_op, !transform.any_op) failures(propagate) {
    ^bb0(%arg3: !transform.any_op, %arg4: !transform.any_op, %arg5: !transform.any_op):
      transform.debug.emit_remark_at %arg4, "first extra" : !transform.any_op
      transform.debug.emit_remark_at %arg5, "second extra" : !transform.any_op
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op, !transform.any_op, !transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op, %arg1: !transform.any_op, %arg2: !transform.any_op):
    "transform.sequence"(%arg0, %arg1, %arg2) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 2>}> ({
    ^bb0(%arg3: !transform.any_op, %arg4: !transform.any_op, %arg5: !transform.any_op):
      "transform.debug.emit_remark_at"(%arg4) <{message = "first extra"}> : (!transform.any_op) -> ()
      "transform.debug.emit_remark_at"(%arg5) <{message = "second extra"}> : (!transform.any_op) -> ()
      "transform.yield"() : () -> ()
    }) : (!transform.any_op, !transform.any_op, !transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
        accept sequence_cover_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    transform.sequence %root : !transform.any_op -> !transform.any_op failures(suppress) {
    ^bb0(%arg0: !transform.any_op):
      %muli = transform.structured.match ops{["arith.muli"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      // Edge case propagating empty handles in splitting.
      %0:3 = split_handle %muli : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      // Test does not crash when accessing the empty handle.
      yield %0#0 : !transform.any_op
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.sequence %arg0 : !transform.any_op -> !transform.any_op failures(suppress) {
    ^bb0(%arg1: !transform.any_op):
      %1 = transform.structured.match ops{["arith.muli"]} in %arg1 : (!transform.any_op) -> !transform.any_op
      %2:3 = split_handle %1 : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      yield %2#0 : !transform.any_op
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.sequence"(%arg0) <{failure_propagation_mode = 2 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
    ^bb0(%arg1: !transform.any_op):
      %1 = "transform.structured.match"(%arg1) <{ops = ["arith.muli"]}> : (!transform.any_op) -> !transform.any_op
      %2:3 = "transform.split_handle"(%1) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op, !transform.any_op)
      "transform.yield"(%2#0) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> !transform.any_op
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
