#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_operand_count`: Check the number of operands of an `Operation`
///
/// `pdl_interp.check_operand_count` operations compare the number of operands
/// of a given operation value with a constant. The comparison is either exact
/// or at_least, with the latter used to compare against a minimum number of
/// expected operands. On success, this operation branches to the true
/// destination, otherwise the false destination is taken.
///
/// Example:
///
/// ```mlir
/// // Check for exact equality.
/// pdl_interp.check_operand_count of %op is 2 -> ^matchDest, ^failureDest
///
/// // Check for at least N operands.
/// pdl_interp.check_operand_count of %op is at_least 2 -> ^matchDest, ^failureDest
/// ```
#[mlir::op(
    "pdl_interp.check_operand_count",
    format = "`of` $inputOp `is` (`at_least` $compareAtLeast^)? $count attr-dict `->` $trueDest `,` $falseDest",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods(
        "count" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        },
        "compareAtLeast" = C::Unit
    ),
    types("inputOp" = Tp::Dialect("pdl.operation"))
)]
pub struct CheckOperandCountOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
    #[attr(name = "compareAtLeast")]
    pub compare_at_least: bool,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept check_operand_count_upstream {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    pdl_interp.check_operand_count of %root is at_least 1 -> ^exact_check, ^end

  ^exact_check:
    pdl_interp.check_operand_count of %root is 2 -> ^pat, ^end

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
    pdl_interp.check_operand_count of %arg0 is at_least 1 -> ^bb1, ^bb3
  ^bb1:  // pred: ^bb0
    pdl_interp.check_operand_count of %arg0 is 2 -> ^bb2, ^bb3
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
    "pdl_interp.check_operand_count"(%arg1)[^bb1, ^bb3] <{compareAtLeast, count = 1 : i32}> : (!pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.check_operand_count"(%arg1)[^bb2, ^bb3] <{count = 2 : i32}> : (!pdl.operation) -> ()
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
