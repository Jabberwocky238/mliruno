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
#[mlir::op("pdl_interp.get_operands", format = "($index^)? `of` $inputOp `:` type($value) attr-dict", results(value), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("index" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }))]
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
    }
}
