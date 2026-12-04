#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.with_pdl_patterns`: Contains PDL patterns available for use in transforms
///
/// This op contains a set of named PDL patterns that are available for the
/// Transform dialect operations to be used for pattern matching. For example,
/// PDLMatchOp can be used to produce a Transform IR value associated with all
/// Payload IR operations that match the pattern as follows:
///
/// ```mlir
/// transform.with_pdl_patterns {
/// ^bb0(%arg0: !transform.any_op):
///   pdl.pattern @my_pattern : benefit(1) {
///     %0 = pdl.operation //...
///     // Regular PDL goes here.
///     pdl.rewrite %0 with "transform.dialect"
///   }
///
///   sequence %arg0 failures(propagate) {
///   ^bb0(%arg1: !transform.any_op):
///     %1 = pdl_match @my_pattern in %arg1
///     // Use %1 as handle
///   }
/// }
/// ```
///
/// Note that the pattern is expected to finish with a `pdl.rewrite` terminator
/// that points to the custom rewriter named "transform.dialect". The rewriter
/// actually does nothing, but the transform application will keep track of the
/// operations that matched the pattern.
///
/// This op is expected to contain `pdl.pattern` operations and exactly one
/// another Transform dialect operation that gets executed with all patterns
/// available. This op is a possible top-level Transform IR op, the argument of
/// its entry block corresponds to either the root op of the payload IR or the
/// ops associated with its operand when provided.
#[mlir::op(
    "transform.with_pdl_patterns",
    default_dialect = "transform",
    format = "($root^ `:` type($root))? attr-dict-with-keyword $body",
    traits(NoTerminator)
)]
pub struct WithPDLPatternsOp<'a> {
    #[slot(root_ty)]
    pub root: Vec<ValueId>,
    pub body: RegionId,
    pub root_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept with_pdl_patterns_accept_0 {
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
        accept with_pdl_patterns_cover_0 {
            input: r#""builtin.module"() ({
  "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    "transform.with_pdl_patterns"() ({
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
    }) : () -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
    transform.with_pdl_patterns {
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
    "transform.with_pdl_patterns"() ({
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
    }) : () -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
