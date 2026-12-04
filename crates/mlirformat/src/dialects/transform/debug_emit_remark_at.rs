#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.debug.emit_remark_at`: Print a message as diagnostic remark attached to payload
///
/// This operation emits a diagnostic remark with the given message at the
/// location of each payload object associated with the argument. The argument
/// may be an operation or a value handle.
///
/// This operation always succeeds.
#[mlir::op(
    "transform.debug.emit_remark_at",
    format = "$at `,` $message attr-dict `:` type($at)"
)]
pub struct EmitRemarkAtOp<'a> {
    #[slot(at_ty)]
    pub at: ValueId,
    pub message: Attribute<'a>,
    pub at_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept debug_emit_remark_at_accept_0 {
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
        accept debug_emit_remark_at_accept_1 {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%root: !transform.any_op) {
    transform.with_pdl_patterns %root : !transform.any_op {
    ^bb0(%arg0: !transform.any_op):
      pdl.pattern @func_return : benefit(1) {
        %0 = pdl.operation "func.return"
        pdl.rewrite %0 with "transform.dialect"
      }

      sequence %arg0 : !transform.any_op failures(propagate) {
      ^bb1(%arg1: !transform.any_op):
        %0 = pdl_match @func_return in %arg1 : (!transform.any_op) -> !transform.op<"func.return">
        transform.debug.emit_remark_at %0, "matched" : !transform.op<"func.return">
      }
    }
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.with_pdl_patterns %arg0 : !transform.any_op {
    ^bb0(%arg1: !transform.any_op):
      pdl.pattern @func_return : benefit(1) {
        %0 = operation "func.return" 
        rewrite %0 with "transform.dialect"
      }
      sequence %arg1 : !transform.any_op failures(propagate) {
      ^bb0(%arg2: !transform.any_op):
        %0 = pdl_match @func_return in %arg2 : (!transform.any_op) -> !transform.op<"func.return">
        transform.debug.emit_remark_at %0, "matched" : !transform.op<"func.return">
      }
    }
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"(%arg0) ({
    ^bb0(%arg1: !transform.any_op):
      "pdl.pattern"() <{benefit = 1 : i16, sym_name = "func_return"}> ({
        %1 = "pdl.operation"() <{attributeValueNames = [], opName = "func.return", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
        "pdl.rewrite"(%1) <{name = "transform.dialect", operandSegmentSizes = array<i32: 1, 0>}> ({
        }) : (!pdl.operation) -> ()
      }) : () -> ()
      "transform.sequence"(%arg1) <{failure_propagation_mode = 1 : i32, operandSegmentSizes = array<i32: 1, 0>}> ({
      ^bb0(%arg2: !transform.any_op):
        %0 = "transform.pdl_match"(%arg2) <{pattern_name = @func_return}> : (!transform.any_op) -> !transform.op<"func.return">
        "transform.debug.emit_remark_at"(%0) <{message = "matched"}> : (!transform.op<"func.return">) -> ()
        "transform.yield"() : () -> ()
      }) : (!transform.any_op) -> ()
    }) : (!transform.any_op) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
