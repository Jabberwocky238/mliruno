#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_attribute_type`: Get the result type of a specified `Attribute`
///
/// `pdl_interp.get_attribute_type` operations get the resulting type of a
/// specific attribute.
///
/// Example:
///
/// ```mlir
/// %type = pdl_interp.get_attribute_type of %attr
/// ```
#[mlir::op(
    "pdl_interp.get_attribute_type",
    format = "`of` $value attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "value" = Tp::Dialect("pdl.attribute"),
        "result" = Tp::Dialect("pdl.type")
    )
)]
pub struct GetAttributeTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[dtype(is = "!pdl.attribute")]
    pub value_ty: Type<'a>,
    #[dtype(is = "!pdl.type")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_attribute_type_doc {
            input: r#"func.func @f(%attr: !pdl.attribute) {
  %type = pdl_interp.get_attribute_type of %attr
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.attribute) {
    %0 = pdl_interp.get_attribute_type of %arg0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.attribute) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.attribute):
    %0 = "pdl_interp.get_attribute_type"(%arg0) : (!pdl.attribute) -> !pdl.type
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
