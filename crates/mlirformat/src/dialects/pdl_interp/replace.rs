#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.replace`: Mark an operation as `replace`d
///
/// `pdl_interp.replaced` operations are used to specify that an operation
/// should be marked as replaced. The semantics of this operation correspond
/// with the `replaceOp` method on a `PatternRewriter`. The set of replacement
/// values must match the number of results specified by the operation.
///
/// Example:
///
/// ```mlir
/// // Replace root node with 2 values:
/// pdl_interp.replace %root with (%val0, %val1 : !pdl.type, !pdl.type)
/// ```
#[mlir::op(
    "pdl_interp.replace",
    format = "$inputOp `with` ` ` `(` ($replValues^ `:` type($replValues))? `)` attr-dict",
    types(
        "inputOp" = Tp::Dialect("pdl.operation"),
        "replValues" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ])
    )
)]
pub struct ReplaceOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[slot(repl_values_ty, name = "replValues")]
    pub repl_values: Vec<ValueId>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    pub repl_values_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept replace_upstream {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    pdl_interp.check_operation_name of %root is "test.op" -> ^pat, ^end

  ^pat:
    pdl_interp.record_match @rewriters::@success(%root : !pdl.operation) : benefit(1), loc([%root]) -> ^end

  ^end:
    pdl_interp.finalize
  }

  module @rewriters {
    pdl_interp.func @success(%root : !pdl.operation) {
      %operand = pdl_interp.get_operand 0 of %root
      pdl_interp.replace %root with (%operand : !pdl.value)
      pdl_interp.finalize
    }
  }
}
"#,
            custom: r#"module @patterns {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    pdl_interp.check_operation_name of %arg0 is "test.op" -> ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    pdl_interp.record_match @rewriters::@success(%arg0 : !pdl.operation) : benefit(1), loc([%arg0]) -> ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success(%arg0: !pdl.operation) {
      %0 = pdl_interp.get_operand 0 of %arg0
      pdl_interp.replace %arg0 with (%0 : !pdl.value)
      pdl_interp.finalize
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg1: !pdl.operation):
    "pdl_interp.check_operation_name"(%arg1)[^bb1, ^bb2] <{name = "test.op"}> : (!pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.record_match"(%arg1, %arg1)[^bb2] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "rewriters"}> ({
    "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "success"}> ({
    ^bb0(%arg0: !pdl.operation):
      %0 = "pdl_interp.get_operand"(%arg0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.replace"(%arg0, %0) : (!pdl.operation, !pdl.value) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept replace_cover_0 {
            input: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg1: !pdl.operation):
    "pdl_interp.check_operation_name"(%arg1)[^bb1, ^bb2] <{name = "test.op"}> : (!pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.record_match"(%arg1, %arg1)[^bb2] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "rewriters"}> ({
    "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "success"}> ({
    ^bb0(%arg0: !pdl.operation):
      %0 = "pdl_interp.get_operand"(%arg0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.replace"(%arg0) : (!pdl.operation) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module @patterns {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    pdl_interp.check_operation_name of %arg0 is "test.op" -> ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    pdl_interp.record_match @rewriters::@success(%arg0 : !pdl.operation) : benefit(1), loc([%arg0]) -> ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success(%arg0: !pdl.operation) {
      %0 = pdl_interp.get_operand 0 of %arg0
      pdl_interp.replace %arg0 with ()
      pdl_interp.finalize
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg1: !pdl.operation):
    "pdl_interp.check_operation_name"(%arg1)[^bb1, ^bb2] <{name = "test.op"}> : (!pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.record_match"(%arg1, %arg1)[^bb2] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "rewriters"}> ({
    "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "success"}> ({
    ^bb0(%arg0: !pdl.operation):
      %0 = "pdl_interp.get_operand"(%arg0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.replace"(%arg0) : (!pdl.operation) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
