#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_type`: Compare a type to a known value
///
/// `pdl_interp.check_type` operations compare a type with a statically known
/// type. On success, this operation branches to the true destination, otherwise
/// the false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.check_type %type is i32 -> ^matchDest, ^failureDest
/// ```
#[mlir::op(
    "pdl_interp.check_type",
    format = "$value `is` $type attr-dict `->` $trueDest `,` $falseDest",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("type" = C::Type(None)),
    types("value" = Tp::Dialect("pdl.type"))
)]
pub struct CheckTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = "!pdl.type")]
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept check_type_upstream {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    %attr = pdl_interp.get_attribute "test_attr" of %root
    pdl_interp.is_not_null %attr : !pdl.attribute -> ^pat1, ^end

  ^pat1:
    %type = pdl_interp.get_attribute_type of %attr
    pdl_interp.check_type %type is i32 -> ^pat2, ^end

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
    %0 = pdl_interp.get_attribute "test_attr" of %arg0
    pdl_interp.is_not_null %0 : !pdl.attribute -> ^bb1, ^bb3
  ^bb1:  // pred: ^bb0
    %1 = pdl_interp.get_attribute_type of %0
    pdl_interp.check_type %1 is i32 -> ^bb2, ^bb3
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
    %1 = "pdl_interp.get_attribute"(%arg1) <{name = "test_attr"}> : (!pdl.operation) -> !pdl.attribute
    "pdl_interp.is_not_null"(%1)[^bb1, ^bb3] : (!pdl.attribute) -> ()
  ^bb1:  // pred: ^bb0
    %2 = "pdl_interp.get_attribute_type"(%1) : (!pdl.attribute) -> !pdl.type
    "pdl_interp.check_type"(%2)[^bb2, ^bb3] <{type = i32}> : (!pdl.type) -> ()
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
