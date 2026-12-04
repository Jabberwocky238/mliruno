#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.min`: Elementwise minimum
///
/// Computes the elementwise minimum of two sizes or shapes with equal ranks.
/// If either operand is an error, then an error will be propagated to the
/// result. If the input types mismatch or the ranks do not match, then the
/// result is an error.
#[mlir::op(
    "shape.min",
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
pub struct MinOp<'a> {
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
        accept min_accept_0 {
            input: r#"func.func @min_same_arg(%a: !shape.shape) -> !shape.shape {
  %1 = shape.min %a, %a : !shape.shape, !shape.shape -> !shape.shape
  return %1 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @min_same_arg(%arg0: !shape.shape) -> !shape.shape {
    %0 = shape.min %arg0, %arg0 : !shape.shape, !shape.shape -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.shape, sym_name = "min_same_arg"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.min"(%arg0, %arg0) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
