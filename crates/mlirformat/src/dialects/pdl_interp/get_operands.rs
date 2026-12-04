#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_operands`: Get a specified operand group from an `Operation`
///
/// `pdl_interp.get_operands` operations try to get a specific operand
/// group from an operation. If the expected result is a single Value, null is
/// returned if the operand group is not of size 1. If a range is expected,
/// null is returned if the operand group is invalid. If no index is provided,
/// the returned operand group corresponds to all operands of the operation.
///
/// Example:
///
/// ```mlir
/// // Get the first group of operands from an operation, and expect a single
/// // element.
/// %operand = pdl_interp.get_operands 0 of %op : !pdl.value
///
/// // Get the first group of operands from an operation.
/// %operands = pdl_interp.get_operands 0 of %op : !pdl.range<value>
///
/// // Get all of the operands from an operation.
/// %operands = pdl_interp.get_operands of %op : !pdl.range<value>
/// ```
#[mlir::op(
    "pdl_interp.get_operands",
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
pub struct GetOperandsOp<'a> {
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
        accept get_operands_doc {
            input: r#"func.func @f(%op: !pdl.operation) {
  // Get the first group of operands from an operation, and expect a single
  // element.
  %operand = pdl_interp.get_operands 0 of %op : !pdl.value
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    %0 = pdl_interp.get_operands 0 of %arg0 : !pdl.value
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl_interp.get_operands"(%arg0) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept get_operands_cover_0 {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    pdl_interp.check_operand_count of %root is 2 -> ^pat1, ^end

  ^pat1:
    %operands = pdl_interp.get_operands 0 of %root : !pdl.range<value>
    %full_operands = pdl_interp.get_operands of %root : !pdl.range<value>
    pdl_interp.are_equal %operands, %full_operands : !pdl.range<value> -> ^pat2, ^end

  ^pat2:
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
    pdl_interp.check_operand_count of %arg0 is 2 -> ^bb1, ^bb3
  ^bb1:  // pred: ^bb0
    %0 = pdl_interp.get_operands 0 of %arg0 : !pdl.range<value>
    %1 = pdl_interp.get_operands of %arg0 : !pdl.range<value>
    pdl_interp.are_equal %0, %1 : !pdl.range<value> -> ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    pdl_interp.record_match @rewriters::@success(%arg0 : !pdl.operation) : benefit(1), loc([%arg0]) -> ^bb3
  ^bb3:  // 3 preds: ^bb0, ^bb1, ^bb2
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
    "pdl_interp.check_operand_count"(%arg1)[^bb1, ^bb3] <{count = 2 : i32}> : (!pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    %1 = "pdl_interp.get_operands"(%arg1) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.range<value>
    %2 = "pdl_interp.get_operands"(%arg1) : (!pdl.operation) -> !pdl.range<value>
    "pdl_interp.are_equal"(%1, %2)[^bb2, ^bb3] : (!pdl.range<value>, !pdl.range<value>) -> ()
  ^bb2:  // pred: ^bb1
    "pdl_interp.record_match"(%arg1, %arg1)[^bb3] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb3:  // 3 preds: ^bb0, ^bb1, ^bb2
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
