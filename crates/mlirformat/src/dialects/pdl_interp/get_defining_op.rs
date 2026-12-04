#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_defining_op`: Get the defining operation of a `Value`
///
/// `pdl_interp.get_defining_op` operations try to get the defining operation
/// of a specific value or range of values. In the case of range, the defining
/// op of the first value is returned. If the value is not an operation result
/// or range of operand results, null is returned.
///
/// Example:
///
/// ```mlir
/// %op = pdl_interp.get_defining_op of %value : !pdl.value
/// ```
#[mlir::op(
    "pdl_interp.get_defining_op",
    format = "`of` $value `:` type($value) attr-dict",
    results(input_op),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "value" = Tp::Or(&[
            Tp::Dialect("pdl.value"),
            Tp::Dialect("pdl.range")
        ]),
        "inputOp" = Tp::Dialect("pdl.operation")
    )
)]
pub struct GetDefiningOpOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub value_ty: Type<'a>,
    #[dtype(is = "!pdl.operation")]
    pub input_op: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_defining_op_doc {
            input: r#"func.func @f(%value: !pdl.value) {
  %op = pdl_interp.get_defining_op of %value : !pdl.value
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.value) {
    %0 = pdl_interp.get_defining_op of %arg0 : !pdl.value
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.value):
    %0 = "pdl_interp.get_defining_op"(%arg0) : (!pdl.value) -> !pdl.operation
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
