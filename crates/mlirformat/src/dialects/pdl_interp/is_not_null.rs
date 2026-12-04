#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.is_not_null`: Check if a positional value is non-null
///
/// `pdl_interp.is_not_null` operations check that a positional value or range
/// exists. For ranges, this does not mean that the range was simply empty. On
/// success, this operation branches to the true destination. Otherwise, the
/// false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.is_not_null %value : !pdl.value -> ^matchDest, ^failureDest
/// ```
#[mlir::op(
    "pdl_interp.is_not_null",
    format = "$value `:` type($value) attr-dict `->` $trueDest `,` $falseDest",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects()
)]
pub struct IsNotNullOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept is_not_null_upstream {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    %vals = pdl_interp.get_results of %root : !pdl.range<value>
    %val1 = pdl_interp.extract 1 of %vals : !pdl.value
    pdl_interp.is_not_null %val1 : !pdl.value -> ^success, ^end
  ^success:
    pdl_interp.record_match @rewriters::@success(%root : !pdl.operation) : benefit(1), loc([%root]) -> ^end
  ^end:
    pdl_interp.finalize
  }

  module @rewriters {
    pdl_interp.func @success(%matched : !pdl.operation) {
      %op = pdl_interp.create_operation "test.success"
      pdl_interp.erase %matched
      pdl_interp.finalize
    }
  }
}
"#,
            custom: r#"module @patterns {
  pdl_interp.func @matcher(%arg0: !pdl.operation) {
    %0 = pdl_interp.get_results of %arg0 : !pdl.range<value>
    %1 = pdl_interp.extract 1 of %0 : !pdl.value
    pdl_interp.is_not_null %1 : !pdl.value -> ^bb1, ^bb2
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
    %1 = "pdl_interp.get_results"(%arg1) : (!pdl.operation) -> !pdl.range<value>
    %2 = "pdl_interp.extract"(%1) <{index = 1 : i32}> : (!pdl.range<value>) -> !pdl.value
    "pdl_interp.is_not_null"(%2)[^bb1, ^bb2] : (!pdl.value) -> ()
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
    }
}
