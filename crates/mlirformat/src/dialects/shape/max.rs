#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.max`: Elementwise maximum
///
/// Computes the elementwise maximum of two sizes or shapes with equal ranks.
/// If either operand is an error, then an error will be propagated to the
/// result. If the input types mismatch or the ranks do not match, then the
/// result is an error.
#[mlir::op(
    "shape.max",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsCommutative
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Dialect("shape.shape")
        ]),
        "rhs" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Dialect("shape.shape")
        ]),
        "result" = Tp::Or(&[
            Tp::Dialect("shape.size"),
            Tp::Dialect("shape.shape")
        ])
    )
)]
pub struct MaxOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    pub lhs_ty: Type<'a>,
    pub rhs_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept max_accept_0 {
            input: r#"func.func @max_same_arg(%a: !shape.shape) -> !shape.shape {
  %1 = shape.max %a, %a : !shape.shape, !shape.shape -> !shape.shape
  return %1 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @max_same_arg(%arg0: !shape.shape) -> !shape.shape {
    %0 = shape.max %arg0, %arg0 : !shape.shape, !shape.shape -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "max_same_arg"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.max"(%arg0, %arg0) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
