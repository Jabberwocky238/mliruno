#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.create_types`: Create an interpreter handle to a range of constant `Type`s
///
/// `pdl_interp.create_types` operations generate a handle within the
/// interpreter for a specific range of constant type values.
///
/// Example:
///
/// ```mlir
/// pdl_interp.create_types [i64, i64]
/// ```
#[mlir::op(
    "pdl_interp.create_types",
    format = "$value attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("value" = C::TypeArray),
    types("result" = Tp::Dialect("pdl.range"))
)]
pub struct CreateTypesOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = "!pdl.range<type>", strip = "pdl.range")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept create_types_doc {
            input: r#"pdl_interp.create_types [i64, i64]
"#,
            custom: r#"module {
  %0 = pdl_interp.create_types [i64, i64]
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "pdl_interp.create_types"() <{value = [i64, i64]}> : () -> !pdl.range<type>
}) : () -> ()

"#,
        }
    }
}
