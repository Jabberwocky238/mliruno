#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.constant`: Pointer constant operation
///
/// The `constant` operation produces a pointer constant. The attribute must be
/// a typed attribute of pointer type.
///
/// Example:
///
/// ```mlir
/// // Create a null pointer
/// %null = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
/// ```
#[mlir::op(
    "ptr.constant",
    format = "attr-dict $value",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    types("result" = Tp::Dialect("ptr.ptr")),
    matches("all of {value, result} have same type" = Same(
        What::Type,
        &[
            "value",
            "result"
        ]
    ))
)]
pub struct ConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(of = value, strip = "ptr.ptr")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_doc {
            input: r#"// Create a null pointer
%null = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
"#,
            custom: r#"module {
  %0 = ptr.constant #ptr.null : !ptr.ptr<#ptr.generic_space>
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "ptr.constant"() <{value = #ptr.null : !ptr.ptr<#ptr.generic_space>}> : () -> !ptr.ptr<#ptr.generic_space>
}) : () -> ()

"#,
        }
    }
}
