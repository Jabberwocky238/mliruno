#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.const_witness`: An operation that returns a statically known witness value
///
/// This operation represents a statically known witness result. This can be
/// often used to canonicalize/fold constraint and assuming code that will always
/// pass.
///
/// ```mlir
/// %0 = shape.const_shape [1,2,3]
/// %1 = shape.const_shape [1,2,3]
/// %w0 = shape.cstr_eq(%0, %1) // Can be folded to "const_witness true"
/// %w1 = shape.const_witness true
/// %w2 = shape.assuming_all(%w0, %w2) // Can be folded to "const_witness true"
/// ```
#[mlir::op(
    "shape.const_witness",
    format = "$passing attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("passing" = C::Bool),
    types("result" = Tp::Dialect("shape.witness"))
)]
pub struct ConstWitnessOp<'a> {
    pub passing: Attribute<'a>,
    #[dtype(is = "!shape.witness")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept const_witness_doc {
            input: r#"%w1 = shape.const_witness true
"#,
            custom: r#"module {
  %0 = shape.const_witness true
}

"#,
            generic: r#""builtin.module"() ({
  %0 = "shape.const_witness"() <{passing = true}> : () -> !shape.witness
}) : () -> ()

"#,
        }
    }
}
