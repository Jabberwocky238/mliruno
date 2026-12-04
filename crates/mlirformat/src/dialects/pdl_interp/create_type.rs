#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.create_type`: Create an interpreter handle to a constant `Type`
///
/// `pdl_interp.create_type` operations generate a handle within the interpreter
/// for a specific constant type value.
///
/// Example:
///
/// ```mlir
/// pdl_interp.create_type i64
/// ```
#[mlir::op(
    "pdl_interp.create_type",
    format = "$value attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("value" = C::Type(None)),
    types("result" = Tp::Dialect("pdl.type"))
)]
pub struct CreateTypeOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!pdl.type")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_type_doc {
            input: r#"pdl_interp.create_type i64
"#,
            custom: r#"module {
  %0 = pdl_interp.create_type i64
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "pdl_interp.create_type"() <{value = i64}> : () -> !pdl.type
}) : () -> ()

"#,
        }
    }
}
