#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.switch_type`: Switch on a `Type` value
///
/// `pdl_interp.switch_type` operations compare a type with a set of statically
/// known types. If the value matches one of the provided case values the
/// destination for that case value is taken, otherwise the default destination
/// is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.switch_type %type to [i32, i64] -> ^i32Dest, ^i64Dest, ^defaultDest
/// ```
#[mlir::op(
    "pdl_interp.switch_type",
    format = "$value `to` $caseValues `(` $cases `)` attr-dict `->` $defaultDest",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("caseValues" = C::TypeArray),
    types("value" = Tp::Dialect("pdl.type"))
)]
pub struct SwitchTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "caseValues")]
    pub case_values: Attribute<'a>,
    #[successor(name = "defaultDest")]
    pub default_dest: BlockId,
    #[successor]
    pub cases: Vec<BlockId>,
    #[dtype(is = "!pdl.type")]
    pub value_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept switch_type_upstream {
            input: r#"module @patterns {
  pdl_interp.func @matcher(%root : !pdl.operation) {
    %attr = pdl_interp.get_attribute "test_attr" of %root
    pdl_interp.is_not_null %attr : !pdl.attribute -> ^pat1, ^end

  ^pat1:
    %type = pdl_interp.get_attribute_type of %attr
    pdl_interp.switch_type %type to [i32, i64](^pat2, ^end) -> ^end

  ^pat2:
    pdl_interp.switch_type %type to [i16, i64](^end, ^end) -> ^pat3

  ^pat3:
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
    pdl_interp.is_not_null %0 : !pdl.attribute -> ^bb1, ^bb4
  ^bb1:  // pred: ^bb0
    %1 = pdl_interp.get_attribute_type of %0
    pdl_interp.switch_type %1 to [i32, i64](^bb2, ^bb4) -> ^bb4
  ^bb2:  // pred: ^bb1
    pdl_interp.switch_type %1 to [i16, i64](^bb4, ^bb4) -> ^bb3
  ^bb3:  // pred: ^bb2
    pdl_interp.record_match @rewriters::@success(%arg0 : !pdl.operation) : benefit(1), loc([%arg0]) -> ^bb4
  ^bb4:  // 6 preds: ^bb0, ^bb1, ^bb1, ^bb2, ^bb2, ^bb3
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
    "pdl_interp.is_not_null"(%1)[^bb1, ^bb4] : (!pdl.attribute) -> ()
  ^bb1:  // pred: ^bb0
    %2 = "pdl_interp.get_attribute_type"(%1) : (!pdl.attribute) -> !pdl.type
    "pdl_interp.switch_type"(%2)[^bb4, ^bb2, ^bb4] <{caseValues = [i32, i64]}> : (!pdl.type) -> ()
  ^bb2:  // pred: ^bb1
    "pdl_interp.switch_type"(%2)[^bb3, ^bb4, ^bb4] <{caseValues = [i16, i64]}> : (!pdl.type) -> ()
  ^bb3:  // pred: ^bb2
    "pdl_interp.record_match"(%arg1, %arg1)[^bb4] <{benefit = 1 : i16, operandSegmentSizes = array<i32: 1, 1>, rewriter = @rewriters::@success}> : (!pdl.operation, !pdl.operation) -> ()
  ^bb4:  // 6 preds: ^bb0, ^bb1, ^bb1, ^bb2, ^bb2, ^bb3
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
