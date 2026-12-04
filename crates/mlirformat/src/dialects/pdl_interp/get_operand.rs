#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_operand`: Get a specified operand from an `Operation`
///
/// `pdl_interp.get_operand` operations try to get a specific operand from an
/// operation If the operation does not have an operand for the given index, a
/// null value is returned.
///
/// Example:
///
/// ```mlir
/// %operand = pdl_interp.get_operand 1 of %op
/// ```
#[mlir::op(
    "pdl_interp.get_operand",
    format = "$index `of` $inputOp attr-dict",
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
        "value" = Tp::Dialect("pdl.value")
    )
)]
pub struct GetOperandOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    #[dtype(is = "!pdl.value")]
    pub value: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_operand_doc {
            input: r#"func.func @f(%op: !pdl.operation) {
  %operand = pdl_interp.get_operand 1 of %op
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    %0 = pdl_interp.get_operand 1 of %arg0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl_interp.get_operand"(%arg0) <{index = 1 : i32}> : (!pdl.operation) -> !pdl.value
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
