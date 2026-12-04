#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.operation_name`: Matches a single operation of one of the given kinds
///
/// Succeeds if the operation associated with the operand handle has one of the
/// given operation names. Produces a silenceable failure otherwise.
///
/// If more than one payload operation is associated with the operand handle,
/// produces a definite failure.
#[mlir::op(
    "transform.match.operation_name",
    format = "$operand_handle $op_names attr-dict `:` type($operand_handle)",
    traits(SingleOpMatcherOpTrait),
    effects(custom)
)]
pub struct MatchOperationNameOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub op_names: Attribute<'a>,
    pub operand_handle_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept match_operation_name_upstream {
            input: r#"module attributes { transform.with_named_sequence } {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.collect_matching @matcher in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %0, "matched" : !transform.any_op
    transform.yield
  }

  transform.named_sequence @matcher(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.match.operation_name %arg0 ["transform.debug.emit_remark_at", "transform.collect_matching"] : !transform.any_op
    transform.yield %arg0 : !transform.any_op
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    %0 = transform.collect_matching @matcher in %arg0 : (!transform.any_op) -> !transform.any_op
    transform.debug.emit_remark_at %0, "matched" : !transform.any_op
    transform.yield 
  }
  transform.named_sequence @matcher(%arg0: !transform.any_op {transform.readonly}) -> !transform.any_op {
    transform.match.operation_name %arg0 ["transform.debug.emit_remark_at", "transform.collect_matching"] : !transform.any_op
    transform.yield %arg0 : !transform.any_op
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg1: !transform.any_op):
    %0 = "transform.collect_matching"(%arg1) <{matcher = @matcher}> : (!transform.any_op) -> !transform.any_op
    "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> !transform.any_op, sym_name = "matcher"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.match.operation_name"(%arg0) <{op_names = ["transform.debug.emit_remark_at", "transform.collect_matching"]}> : (!transform.any_op) -> ()
    "transform.yield"(%arg0) : (!transform.any_op) -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
