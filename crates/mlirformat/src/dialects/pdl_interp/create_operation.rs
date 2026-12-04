#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.create_operation`: Create an instance of a specific `Operation`
///
/// `pdl_interp.create_operation` operations create an `Operation` instance with
/// the specified attributes, operands, and result types. See `pdl.operation`
/// for a more detailed description on the general interpretation of the arguments
/// to this operation.
///
/// Example:
///
/// ```mlir
/// // Create an instance of a `foo.op` operation.
/// %op = pdl_interp.create_operation "foo.op"(%arg0 : !pdl.value) {"attrA" = %attr0} -> (%type : !pdl.type)
///
/// // Create an instance of a `foo.op` operation that has inferred result types
/// // (using the InferTypeOpInterface).
/// %op = pdl_interp.create_operation "foo.op"(%arg0 : !pdl.value) {"attrA" = %attr0} -> <inferred>
/// ```
#[mlir::op(
    "pdl_interp.create_operation",
    format = "$name (`(` $inputOperands^ `:` type($inputOperands) `)`)? `` custom<CreateOperationOpAttributes>($inputAttributes, $inputAttributeNames) custom<CreateOperationOpResults>($inputResultTypes, type($inputResultTypes), $inferredResultTypes) attr-dict",
    results(result_op),
    traits(AttrSizedOperandSegments),
    ods(
        "name" = C::Str,
        "inferredResultTypes" = C::Unit
    ),
    types(
        "inputOperands" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ]),
        "inputAttributes" = Tp::Dialect("pdl.attribute"),
        "inputResultTypes" = Tp::Or(&[
            Tp::Dialect("pdl.type"),
            Tp::Dialect("pdl.range")
        ]),
        "resultOp" = Tp::Dialect("pdl.operation")
    )
)]
pub struct CreateOperationOp<'a> {
    #[slot(input_operands_ty, name = "inputOperands")]
    pub input_operands: Vec<ValueId>,
    #[slot(input_attributes_ty, name = "inputAttributes")]
    pub input_attributes: Vec<ValueId>,
    #[slot(input_result_types_ty, name = "inputResultTypes")]
    pub input_result_types: Vec<ValueId>,
    pub name: Attribute<'a>,
    #[attr(name = "inputAttributeNames")]
    pub input_attribute_names: Attribute<'a>,
    #[attr(name = "inferredResultTypes")]
    pub inferred_result_types: bool,
    pub input_operands_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.attribute")]
    pub input_attributes_ty: Type<'a>,
    pub input_result_types_ty: Vec<Type<'a>>,
    #[dtype(is = "!pdl.operation")]
    pub result_op: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_operation_accept_0 {
            input: r#"arith.constant true

func.func @operations(%attribute: !pdl.attribute,
                 %input: !pdl.value,
                 %type: !pdl.type) {
  %op0 = pdl_interp.create_operation "foo.op"(%input : !pdl.value) {"attr" = %attribute} -> (%type : !pdl.type)

  %op1 = pdl_interp.create_operation "foo.op" {"attr" = %attribute} -> (%type : !pdl.type)

  %op2 = pdl_interp.create_operation "foo.op" {"attr" = %attribute, "attr1" = %attribute}

  %op3 = pdl_interp.create_operation "foo.op"(%input : !pdl.value) -> (%type : !pdl.type)

  %op4 = pdl_interp.create_operation "arith.constant" -> <inferred>

  pdl_interp.finalize
}
"#,
            custom: r#"module {
  %true = arith.constant true
  func.func @operations(%arg0: !pdl.attribute, %arg1: !pdl.value, %arg2: !pdl.type) {
    %0 = pdl_interp.create_operation "foo.op"(%arg1 : !pdl.value) {"attr" = %arg0}  -> (%arg2 : !pdl.type)
    %1 = pdl_interp.create_operation "foo.op" {"attr" = %arg0}  -> (%arg2 : !pdl.type)
    %2 = pdl_interp.create_operation "foo.op" {"attr" = %arg0, "attr1" = %arg0} 
    %3 = pdl_interp.create_operation "foo.op"(%arg1 : !pdl.value)  -> (%arg2 : !pdl.type)
    %4 = pdl_interp.create_operation "arith.constant"  -> <inferred>
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "arith.constant"() <{value = true}> : () -> i1
  "func.func"() <{function_type = (!pdl.attribute, !pdl.value, !pdl.type) -> (), sym_name = "operations"}> ({
  ^bb0(%arg0: !pdl.attribute, %arg1: !pdl.value, %arg2: !pdl.type):
    %1 = "pdl_interp.create_operation"(%arg1, %arg0, %arg2) <{inputAttributeNames = ["attr"], name = "foo.op", operandSegmentSizes = array<i32: 1, 1, 1>}> : (!pdl.value, !pdl.attribute, !pdl.type) -> !pdl.operation
    %2 = "pdl_interp.create_operation"(%arg0, %arg2) <{inputAttributeNames = ["attr"], name = "foo.op", operandSegmentSizes = array<i32: 0, 1, 1>}> : (!pdl.attribute, !pdl.type) -> !pdl.operation
    %3 = "pdl_interp.create_operation"(%arg0, %arg0) <{inputAttributeNames = ["attr", "attr1"], name = "foo.op", operandSegmentSizes = array<i32: 0, 2, 0>}> : (!pdl.attribute, !pdl.attribute) -> !pdl.operation
    %4 = "pdl_interp.create_operation"(%arg1, %arg2) <{inputAttributeNames = [], name = "foo.op", operandSegmentSizes = array<i32: 1, 0, 1>}> : (!pdl.value, !pdl.type) -> !pdl.operation
    %5 = "pdl_interp.create_operation"() <{inferredResultTypes, inputAttributeNames = [], name = "arith.constant", operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> !pdl.operation
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
