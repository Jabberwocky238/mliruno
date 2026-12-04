#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_results`: Get a specified result group from an `Operation`
///
/// `pdl_interp.get_results` operations try to get a specific result group
/// from an operation. If the expected result is a single Value, null is
/// returned if the result group is not of size 1. If a range is expected,
/// null is returned if the result group is invalid. If no index is provided,
/// the returned operand group corresponds to all results of the operation.
///
/// Example:
///
/// ```mlir
/// // Get the first group of results from an operation, and expect a single
/// // element.
/// %result = pdl_interp.get_results 0 of %op : !pdl.value
///
/// // Get the first group of results from an operation.
/// %results = pdl_interp.get_results 0 of %op : !pdl.range<value>
///
/// // Get all of the results from an operation.
/// %results = pdl_interp.get_results of %op : !pdl.range<value>
/// ```
#[mlir::op(
    "pdl_interp.get_results",
    format = "($index^)? `of` $inputOp `:` type($value) attr-dict",
    results(value),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("index" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: Some(0),
        cases: None
    }),
    types(
        "inputOp" = Tp::Dialect("pdl.operation"),
        "value" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ])
    )
)]
pub struct GetResultsOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(int = "i32")]
    pub index: Option<Attribute<'a>>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    pub value: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_results_doc {
            input: r#"func.func @f(%op: !pdl.operation) {
  // Get the first group of results from an operation, and expect a single
  // element.
  %result = pdl_interp.get_results 0 of %op : !pdl.value
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    %0 = pdl_interp.get_results 0 of %arg0 : !pdl.value
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl_interp.get_results"(%arg0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept get_results_cover_0 {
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
