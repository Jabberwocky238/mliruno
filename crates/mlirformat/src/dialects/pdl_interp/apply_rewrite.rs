#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.apply_rewrite`: Invoke and apply an externally registered rewrite method
///
/// `pdl_interp.apply_rewrite` operations invoke an external rewriter that has
/// been registered with the interpreter to perform the rewrite after a
/// successful match. The rewrite is passed a set of positional arguments. The
/// rewrite function may return any number of results.
///
/// Example:
///
/// ```mlir
/// // Rewriter operating solely on the root operation.
/// pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation)
///
/// // Rewriter operating solely on the root operation and return an attribute.
/// %attr = pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation) : !pdl.attribute
///
/// // Rewriter operating on the root operation along with additional arguments
/// // from the matcher.
/// pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation, %value : !pdl.value)
/// ```
#[mlir::op(
    "pdl_interp.apply_rewrite",
    format = "$name (`(` $args^ `:` type($args) `)`)? (`:` type($results)^)? attr-dict",
    results(results),
    ods("name" = C::Str)
)]
pub struct ApplyRewriteOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_rewrite_doc {
            input: r#"func.func @f(%root: !pdl.operation) {
  // Rewriter operating solely on the root operation.
  pdl_interp.apply_rewrite "rewriter"(%root : !pdl.operation)
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    pdl_interp.apply_rewrite "rewriter"(%arg0 : !pdl.operation)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    "pdl_interp.apply_rewrite"(%arg0) <{name = "rewriter"}> : (!pdl.operation) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_rewrite_cover_0 {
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
      %op = pdl_interp.apply_rewrite "creator"(%root : !pdl.operation) : !pdl.operation
      pdl_interp.erase %root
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
      %0 = pdl_interp.apply_rewrite "creator"(%arg0 : !pdl.operation) : !pdl.operation
      pdl_interp.erase %arg0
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
      %0 = "pdl_interp.apply_rewrite"(%arg0) <{name = "creator"}> : (!pdl.operation) -> !pdl.operation
      "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_rewrite_cover_1 {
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
      %attr = pdl_interp.apply_rewrite "str_creator" : !pdl.attribute
      %type = pdl_interp.apply_rewrite "type_creator" : !pdl.type
      %newOp = pdl_interp.create_operation "test.success" {"attr" = %attr} -> (%type : !pdl.type)
      pdl_interp.erase %root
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
      %0 = pdl_interp.apply_rewrite "str_creator" : !pdl.attribute
      %1 = pdl_interp.apply_rewrite "type_creator" : !pdl.type
      %2 = pdl_interp.create_operation "test.success" {"attr" = %0}  -> (%1 : !pdl.type)
      pdl_interp.erase %arg0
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
      %0 = "pdl_interp.apply_rewrite"() <{name = "str_creator"}> : () -> !pdl.attribute
      %1 = "pdl_interp.apply_rewrite"() <{name = "type_creator"}> : () -> !pdl.type
      %2 = "pdl_interp.create_operation"(%0, %1) <{inputAttributeNames = ["attr"], name = "test.success", operandSegmentSizes = array<i32: 0, 1, 1>}> : (!pdl.attribute, !pdl.type) -> !pdl.operation
      "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
