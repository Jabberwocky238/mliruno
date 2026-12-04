#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.record_match`: Record the metadata for a successful pattern match
///
/// `pdl_interp.record_match` operations record a successful pattern match with
/// the interpreter and branch to the next part of the matcher. The metadata
/// recorded by these operations correspond to a specific `pdl.pattern`, as well
/// as what values were used during that match that should be propagated to the
/// rewriter.
///
/// Example:
///
/// ```mlir
/// pdl_interp.record_match @rewriters::myRewriter(%root : !pdl.operation) : benefit(1), loc([%root, %op1]), root("foo.op") -> ^nextDest
/// ```
#[mlir::op(
    "pdl_interp.record_match",
    format = "$rewriter (`(` $inputs^ `:` type($inputs) `)`)? `:` `benefit` `(` $benefit `)` `,` (`generatedOps` `(` $generatedOps^ `)` `,`)? `loc` `(` `[` $matchedOps `]` `)` (`,` `root` `(` $rootKind^ `)`)? attr-dict `->` $dest",
    traits(
        AttrSizedOperandSegments,
        IsTerminator
    ),
    ods(
        "rewriter" = C::SymbolRef,
        "rootKind" = C::Str,
        "benefit" = C::Int {
            width: 16,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        }
    ),
    types("matchedOps" = Tp::Dialect("pdl.operation"))
)]
pub struct RecordMatchOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(matched_ops_ty, name = "matchedOps")]
    pub matched_ops: Vec<ValueId>,
    pub rewriter: Attribute<'a>,
    #[attr(name = "rootKind")]
    pub root_kind: Option<Attribute<'a>>,
    #[attr(name = "generatedOps")]
    pub generated_ops: Option<Attribute<'a>>,
    #[attr(int = "i16")]
    pub benefit: Attribute<'a>,
    #[successor]
    pub dest: BlockId,
    pub inputs_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.operation")]
    pub matched_ops_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept record_match_upstream {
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
      %op = pdl_interp.create_operation "test.success"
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
      %0 = pdl_interp.create_operation "test.success" 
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
      %0 = "pdl_interp.create_operation"() <{inputAttributeNames = [], name = "test.success", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
      "pdl_interp.erase"(%arg0) : (!pdl.operation) -> ()
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept record_match_variant4_hand_cover_0 {
            input: r#"module @matcher {
  pdl_interp.func @matcher(%root: !pdl.operation) {
    pdl_interp.record_match @rewriters::@success(%root : !pdl.operation) : benefit(1), generatedOps(["foo.op"]), loc([%root]), root("foo.op") -> ^end
  ^end:
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success(%root: !pdl.operation) {
      pdl_interp.finalize
    }
  }
}
"#,
            custom: r#"module @matcher {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    pdl_interp.record_match @rewriters::@success(%arg0 : !pdl.operation) : benefit(1), generatedOps(["foo.op"]), loc([%arg0]), root("foo.op") -> ^bb1
  ^bb1:  // pred: ^bb0
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success(%arg0: !pdl.operation) {
      pdl_interp.finalize
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "matcher"}> ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg1: !pdl.operation):
    "pdl_interp.record_match"(%arg1, %arg1)[^bb1] <{benefit = 1 : i16, generatedOps = ["foo.op"], operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success, rootKind = "foo.op"}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "rewriters"}> ({
    "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "success"}> ({
    ^bb0(%arg0: !pdl.operation):
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept record_match_variant7_hand_cover_0 {
            input: r#"module @matcher {
  pdl_interp.func @matcher(%root: !pdl.operation) {
    pdl_interp.apply_constraint "C"(%root : !pdl.operation) -> ^bb1, ^bb2
  ^bb1:
    pdl_interp.record_match @rewriters::@success : benefit(1), loc([]), root("foo.op") -> ^bb2
  ^bb2:
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success() {
      pdl_interp.finalize
    }
  }
}
"#,
            custom: r#"module @matcher {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    pdl_interp.apply_constraint "C"(%arg0 : !pdl.operation) -> ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    pdl_interp.record_match @rewriters::@success : benefit(1), loc([]), root("foo.op") -> ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    pdl_interp.finalize
  }
  module @rewriters {
    pdl_interp.func @success() {
      pdl_interp.finalize
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "matcher"}> ({
  "pdl_interp.func"() <{function_type = (!pdl.operation) -> (), sym_name = "matcher"}> ({
  ^bb0(%arg0: !pdl.operation):
    "pdl_interp.apply_constraint"(%arg0)[^bb1, ^bb2] <{isNegated = false, name = "C"}> : (!pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.record_match"()[^bb2] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 0, 0>, rewriter = @rewriters::@success, rootKind = "foo.op"}> : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "rewriters"}> ({
    "pdl_interp.func"() <{function_type = () -> (), sym_name = "success"}> ({
      "pdl_interp.finalize"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
