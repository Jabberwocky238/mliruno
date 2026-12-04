#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.concat`: Concatenates two shapes
///
/// Creates a shape whose dimensions consist of first the dimensions from `lhs`
/// followed by the dimensions of `rhs`.
///
/// Example:
/// concat([2,3], [4,5]) -> [2,3,4,5]
/// concat([], []) -> []
/// concat([], [4,5,6]) -> [4,5,6]
#[mlir::op(
    "shape.concat",
    format = "$lhs `,` $rhs attr-dict `:` type($lhs) `,` type($rhs) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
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
        ]),
        "rhs" = Tp::Or(&[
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
pub struct ConcatOp<'a> {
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
        accept concat_accept_0 {
            input: r#"func.func @f() -> !shape.shape {
  %lhs = shape.const_shape [0, 1] : !shape.shape
  %rhs = shape.const_shape [2, 3] : !shape.shape
  %0 = shape.concat %lhs, %rhs : !shape.shape , !shape.shape -> !shape.shape
  return %0 : !shape.shape
}
"#,
            custom: r#"module {
  func.func @f() -> !shape.shape {
    %0 = shape.const_shape [0, 1] : !shape.shape
    %1 = shape.const_shape [2, 3] : !shape.shape
    %2 = shape.concat %0, %1 : !shape.shape, !shape.shape -> !shape.shape
    return %2 : !shape.shape
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !shape.shape, sym_name = "f"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[0, 1]> : tensor<2xindex>}> : () -> !shape.shape
    %1 = "shape.const_shape"() <{shape = dense<[2, 3]> : tensor<2xindex>}> : () -> !shape.shape
    %2 = "shape.concat"(%0, %1) : (!shape.shape, !shape.shape) -> !shape.shape
    "func.return"(%2) : (!shape.shape) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept concat_accept_1 {
            input: r#"func.func @f() -> tensor<4xindex> {
  %lhs = shape.const_shape [0, 1] : tensor<2xindex>
  %rhs = shape.const_shape [2, 3] : tensor<2xindex>
  %0 = shape.concat %lhs, %rhs : tensor<2xindex>, tensor<2xindex> -> tensor<4xindex>
  return %0 : tensor<4xindex>
}
"#,
            custom: r#"module {
  func.func @f() -> tensor<4xindex> {
    %0 = shape.const_shape [0, 1] : tensor<2xindex>
    %1 = shape.const_shape [2, 3] : tensor<2xindex>
    %2 = shape.concat %0, %1 : tensor<2xindex>, tensor<2xindex> -> tensor<4xindex>
    return %2 : tensor<4xindex>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<4xindex>, sym_name = "f"}> ({
    %0 = "shape.const_shape"() <{shape = dense<[0, 1]> : tensor<2xindex>}> : () -> tensor<2xindex>
    %1 = "shape.const_shape"() <{shape = dense<[2, 3]> : tensor<2xindex>}> : () -> tensor<2xindex>
    %2 = "shape.concat"(%0, %1) : (tensor<2xindex>, tensor<2xindex>) -> tensor<4xindex>
    "func.return"(%2) : (tensor<4xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
