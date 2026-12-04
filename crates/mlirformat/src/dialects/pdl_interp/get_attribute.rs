#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.get_attribute`: Get a specified attribute value from an `Operation`
///
/// `pdl_interp.get_attribute` operations try to get a specific attribute from
/// an operation. If the operation does not have that attribute, a null value is
/// returned.
///
/// Example:
///
/// ```mlir
/// %attr = pdl_interp.get_attribute "attr" of %op
/// ```
#[mlir::op(
    "pdl_interp.get_attribute",
    format = "$name `of` $inputOp attr-dict",
    results(attribute),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("name" = C::Str),
    types(
        "inputOp" = Tp::Dialect("pdl.operation"),
        "attribute" = Tp::Dialect("pdl.attribute")
    )
)]
pub struct GetAttributeOp<'a> {
    #[slot(input_op_ty, name = "inputOp")]
    pub input_op: ValueId,
    pub name: Attribute<'a>,
    #[dtype(is = "!pdl.operation")]
    pub input_op_ty: Type<'a>,
    #[dtype(is = "!pdl.attribute")]
    pub attribute: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept get_attribute_doc {
            input: r#"func.func @f(%op: !pdl.operation) {
  %attr = pdl_interp.get_attribute "attr" of %op
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !pdl.operation) {
    %0 = pdl_interp.get_attribute "attr" of %arg0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.operation) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !pdl.operation):
    %0 = "pdl_interp.get_attribute"(%arg0) <{name = "attr"}> : (!pdl.operation) -> !pdl.attribute
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
