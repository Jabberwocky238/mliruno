#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.switch_operand_count`: Switch on the operand count of an `Operation`
///
/// `pdl_interp.switch_operand_count` operations compare the operand count of a
/// given operation with a set of potential counts. If the value matches one of
/// the provided case values the destination for that case value is taken,
/// otherwise the default destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.switch_operand_count of %op to [10, 2] -> ^10Dest, ^2Dest, ^defaultDest
/// ```
#[mlir::op(
    "pdl_interp.switch_operand_count",
    format = "`of` $inputOp `to` $caseValues `(` $cases `)` attr-dict `->` $defaultDest",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("caseValues" = C::Elements {
        elem: Elem::Int(32),
        shape: None
    }),
    types("inputOp" = Tp::Dialect("pdl.operation"))
)]
pub struct SwitchOperandCountOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(name = "caseValues")]
    pub case_values: Attribute<'a>,
    #[successor(name = "defaultDest")]
    pub default_dest: BlockId,
    #[successor]
    pub cases: Vec<BlockId>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept switch_operand_count_upstream {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    pdl_interp.switch_operand_count of %root to dense<[0, 1]> : vector<2xi32>(^end, ^pat) -> ^end

  ^pat:
    pdl_interp.switch_operand_count of %root to dense<[0, 2]> : vector<2xi32>(^end, ^end) -> ^pat2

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
    pdl_interp.switch_operand_count of %arg0 to dense<[0, 1]> : vector<2xi32>(^bb3, ^bb1) -> ^bb3
  ^bb1:  // pred: ^bb0
    pdl_interp.switch_operand_count of %arg0 to dense<[0, 2]> : vector<2xi32>(^bb3, ^bb3) -> ^bb2
  ^bb2:  // pred: ^bb1
    pdl_interp.record_match @rewriters::@success(%arg0 : !pdl.operation) : benefit(1), loc([%arg0]) -> ^bb3
  ^bb3:  // 5 preds: ^bb0, ^bb0, ^bb1, ^bb1, ^bb2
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
    "pdl_interp.switch_operand_count"(%arg1)[^bb3, ^bb3, ^bb1] <{caseValues = dense<[0, 1]> : vector<2xi32>}> : (!pdl.operation) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.switch_operand_count"(%arg1)[^bb2, ^bb3, ^bb3] <{caseValues = dense<[0, 2]> : vector<2xi32>}> : (!pdl.operation) -> ()
  ^bb2:  // pred: ^bb1
    "pdl_interp.record_match"(%arg1, %arg1)[^bb3] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb3:  // 5 preds: ^bb0, ^bb0, ^bb1, ^bb1, ^bb2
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
