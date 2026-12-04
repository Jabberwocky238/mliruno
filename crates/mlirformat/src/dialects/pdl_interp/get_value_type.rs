#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_value_type`: Get the result type of a specified `Value`
///
/// `pdl_interp.get_value_type` operations get the resulting type of a specific
/// value or range thereof.
///
/// Example:
///
/// ```mlir
/// // Get the type of a single value.
/// %type = pdl_interp.get_value_type of %value : !pdl.type
///
/// // Get the types of a value range.
/// %type = pdl_interp.get_value_type of %values : !pdl.range<type>
/// ```
#[mlir::op(
    "pdl_interp.get_value_type",
    format = "`of` $value `:` type($result) attr-dict",
    results(result),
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
        "result" = Tp::Or(&[
            Tp::Dialect("pdl.type"),
            Tp::Dialect("pdl.range")
        ])
    )
)]
pub struct GetValueTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(pdl_value = result)]
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_value_type_doc {
            input: r#"func.func @f(%value: !pdl.value) {
  // Get the type of a single value.
  %type = pdl_interp.get_value_type of %value : !pdl.type
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.value) {
    %0 = pdl_interp.get_value_type of %arg0 : !pdl.type
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.value):
    %0 = "pdl_interp.get_value_type"(%arg0) : (!pdl.value) -> !pdl.type
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
