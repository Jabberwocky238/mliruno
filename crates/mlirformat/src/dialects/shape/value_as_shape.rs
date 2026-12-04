#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.value_as_shape`: Returns value as a shape
///
/// The operations takes a ValueShape and returns a Shape corresponding to the
/// value.  If the input value cannot be shape (e.g., not a 1D tensor of
/// integral value representing sizes) then this propagages the error shape.
/// E.g.,
///
/// ```mlir
/// // The following
/// %0 = arith.constant dense<[1,2]> : tensor<2xi32>
/// %shape = shape.value_as_shape %0 : tensor<2xi32> -> !shape.shape
/// // is equivalent to
/// %shape' = shape.const_shape [1, 2] : !shape.shape
/// ```
///
/// This operation is the complement of `shape_of` wrt ValueShape values.
#[mlir::op(
    "shape.value_as_shape",
    format = "$arg attr-dict `:` type($arg) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "arg" = Tp::Or(&[
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        None
                    ),
                    Tp::Index
                ]))
            ]),
            Tp::Dialect("shape.value_shape")
        ]),
        "result" = Tp::Or(&[
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ])
    )
)]
pub struct ValueAsShapeOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept value_as_shape_hand {
            input: r#"func.func @f(%t: tensor<2xindex>) -> !shape.shape {
  %r = shape.value_as_shape %t : tensor<2xindex> -> !shape.shape
  return %r : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f(%arg0: tensor<2xindex>) -> !shape.shape {
    %0 = shape.value_as_shape %arg0 : tensor<2xindex> -> !shape.shape
    return %0 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xindex>) -> !shape.shape, sym_name = "f"}> ({
  ^bb0(%arg0: tensor<2xindex>):
    %0 = "shape.value_as_shape"(%arg0) : (tensor<2xindex>) -> !shape.shape
    "func.return"(%0) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
