#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_operation_name`: Check the OperationName of an `Operation`
///
/// `pdl_interp.check_operation_name` operations compare the name of a given
/// operation with a known name. On success, this operation branches to the true
/// destination, otherwise the false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.check_operation_name of %op is "foo.op" -> ^matchDest, ^failureDest
/// ```
#[mlir::op(
    "pdl_interp.check_operation_name",
    format = "`of` $inputOp `is` $name attr-dict `->` $trueDest `,` $falseDest",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("name" = C::Str),
    types("inputOp" = Tp::Dialect("pdl.operation"))
)]
pub struct CheckOperationNameOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    pub name: Attribute<'a>,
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
        accept check_operation_name_upstream {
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
    }
}
