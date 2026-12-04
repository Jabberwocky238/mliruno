#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from pdl_interp.gen.rs ----

/// `pdl_interp.apply_constraint`: Apply a constraint to a set of positional values
///
/// `pdl_interp.apply_constraint` operations apply a generic constraint, that
/// has been registered with the interpreter, with a given set of positional
/// values.
/// The constraint function may return any number of results.
/// On success, this operation branches to the true destination,
/// otherwise the false destination is taken. This behavior can be reversed
/// by setting the attribute `isNegated` to true.
///
/// Example:
///
/// ```mlir
/// // Apply `myConstraint` to the entities defined by `input`, `attr`, and
/// // `op`.
/// pdl_interp.apply_constraint "myConstraint"(%input, %attr, %op : !pdl.value, !pdl.attribute, !pdl.operation) -> ^matchDest, ^failureDest
/// ```
#[mlir::op(
    "pdl_interp.apply_constraint",
    format = "$name `(` $args `:` type($args) `)` (`:` type($results)^)? attr-dict `->` $trueDest `,` $falseDest",
    results(results),
    traits(IsTerminator),
    ods(
        "name" = C::Str,
        "isNegated" = C::Bool
    )
)]
pub struct ApplyConstraintOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub name: Attribute<'a>,
    #[attr(name = "isNegated", default = "false")]
    pub is_negated: Option<Attribute<'a>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_constraint_upstream {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    %new_type:2 = pdl_interp.apply_constraint "op_multiple_returns_failure"(%root : !pdl.operation) : !pdl.type, !pdl.type -> ^pat2, ^end

  ^pat2:
    pdl_interp.record_match @rewriters::@success(%root, %new_type#0 : !pdl.operation, !pdl.type) : benefit(1), loc([%root]) -> ^end

  ^end:
    pdl_interp.finalize
  }

  module @rewriters {
    pdl_interp.func @success(%root : !pdl.operation, %new_type : !pdl.type) {
      %op = pdl_interp.create_operation "test.replaced_by_pattern" -> (%new_type : !pdl.type)
      pdl_interp.erase %root
      pdl_interp.finalize
    }
  }
}
"#,
            custom: r#"module @patterns {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    %0:2 = pdl_interp.apply_constraint "op_multiple_returns_failure"(%arg0 : !pdl.operation) : !pdl.type, !pdl.type -> ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    pdl_interp.record_match @rewriters::@success(%arg0, %0#0 : !pdl.operation, !pdl.type) : benefit(1), loc([%arg0]) -> ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success(%arg0: !pdl.operation, %arg1: !pdl.type) {
      %0 = pdl_interp.create_operation "test.replaced_by_pattern"  -> (%arg1 : !pdl.type)
      pdl_interp.erase %arg0
      pdl_interp.finalize
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg2: !pdl.operation):
    %1:2 = "pdl_interp.apply_constraint"(%arg2)[^bb1, ^bb2] <{isNegated = false, name = "op_multiple_returns_failure"}> : (!pdl.operation) -> (!pdl.type, !pdl.type)
  ^bb1:  // pred: ^bb0
    "pdl_interp.record_match"(%arg2, %1#0, %arg2)[^bb2] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 2, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.type, !pdl.operation) -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "rewriters"}> ({
    "pdl_interp.func"() <{function_type = (!pdl.operation, !pdl.type) -> (), sym_name = "success"}> ({
    ^bb0(%arg0: !pdl.operation, %arg1: !pdl.type):
      %0 = "pdl_interp.create_operation"(%arg1) <{inputAttributeNames = [], name = "test.replaced_by_pattern", operandSegmentSizes = array<i32: 0, 0, 1>}> : (!pdl.type) -> !pdl.operation
      "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_constraint_cover_0 {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    pdl_interp.apply_constraint "multi_entity_constraint"(%root, %root : !pdl.operation, !pdl.operation) -> ^pat, ^end

  ^pat:
    pdl_interp.apply_constraint "single_entity_constraint"(%root : !pdl.operation) -> ^pat2, ^end

  ^pat2:
    pdl_interp.record_match @rewriters::@success(%root : !pdl.operation) : benefit(1), loc([%root]) -> ^end

  ^end:
    pdl_interp.finalize
  }

  module @rewriters {
    pdl_interp.func @success(%root : !pdl.operation) {
      %op = pdl_interp.create_operation "test.replaced_by_pattern"
      pdl_interp.erase %root
      pdl_interp.finalize
    }
  }
}
"#,
            custom: r#"module @patterns {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    pdl_interp.apply_constraint "multi_entity_constraint"(%arg0, %arg0 : !pdl.operation, !pdl.operation) -> ^bb1, ^bb3
  ^bb1:  // pred: ^bb0
    pdl_interp.apply_constraint "single_entity_constraint"(%arg0 : !pdl.operation) -> ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    pdl_interp.record_match @rewriters::@success(%arg0 : !pdl.operation) : benefit(1), loc([%arg0]) -> ^bb3
  ^bb3:  // 3 preds: ^bb0, ^bb1, ^bb2
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success(%arg0: !pdl.operation) {
      %0 = pdl_interp.create_operation "test.replaced_by_pattern" 
      pdl_interp.erase %arg0
      pdl_interp.finalize
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "patterns"}> ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg1: !pdl.operation):
    "pdl_interp.apply_constraint"(%arg1, %arg1)[^bb1, ^bb3] <{isNegated = false, name = "multi_entity_constraint"}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.apply_constraint"(%arg1)[^bb2, ^bb3] <{isNegated = false, name = "single_entity_constraint"}> : (!pdl.operation) -> ()
  ^bb2:  // pred: ^bb1
    "pdl_interp.record_match"(%arg1, %arg1)[^bb3] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb3:  // 3 preds: ^bb0, ^bb1, ^bb2
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "rewriters"}> ({
    "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "success"}> ({
    ^bb0(%arg0: !pdl.operation):
      %0 = "pdl_interp.create_operation"() <{inputAttributeNames = [], name = "test.replaced_by_pattern", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
      "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept apply_constraint_variant7_hand_cover_0 {
            input: r#"pdl_interp.func @matcher(%root: !pdl.operation) {
  "pdl_interp.apply_constraint"() [^bb1, ^bb1] <{name = "C"}> : () -> ()
^bb1:
  pdl_interp.finalize
}
"#,
            custom: r#"module {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    pdl_interp.apply_constraint "C"( : ) -> ^bb1, ^bb1
  ^bb1:  // 2 preds: ^bb0, ^bb0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg0: !pdl.operation):
    "pdl_interp.apply_constraint"()[^bb1, ^bb1] <{isNegated = false, name = "C"}> : () -> ()
  ^bb1:  // 2 preds: ^bb0, ^bb0
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
