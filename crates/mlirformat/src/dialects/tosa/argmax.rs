#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.argmax`: Perform argmax on the input.
///
/// This returns the index with the largest value across the given axis of the
/// input tensor. If multiple locations have equal values, returns the first
/// match along the search axis.
///
/// This operation is not pure. Undefined behaviour may occur if the max index
/// is out of bounds for the output data type.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.argmax",
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods(
        "axis" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "nan_mode" = C::DialectCases(
            "tosa.nan_mode",
            Pick::OneOf(&[
                "PROPAGATE",
                "IGNORE"
            ])
        )
    ),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "input" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ]),
        "output" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ])
    )
)]
pub struct ArgMaxOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    #[attr(dialect = "tosa.nan_mode", default = "<PROPAGATE>")]
    pub nan_mode: Option<Attribute<'a>>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept argmax_accept_0 {
            input: r#"func.func @test_argmax(%arg0: tensor<?xf32>) -> tensor<i32> {
  %0 = "tosa.argmax"(%arg0) {axis = 0 : i32} : (tensor<?xf32>) -> tensor<i32>
  return %0 : tensor<i32>
}
"#,
            custom: r#"module {
  func.func @test_argmax(%arg0: tensor<?xf32>) -> tensor<i32> {
    %0 = tosa.argmax %arg0 {axis = 0 : i32} : (tensor<?xf32>) -> tensor<i32>
    return %0 : tensor<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf32>) -> tensor<i32>, sym_name = "test_argmax"}> ({
  ^bb0(%arg0: tensor<?xf32>):
    %0 = "tosa.argmax"(%arg0) <{axis = 0 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<?xf32>) -> tensor<i32>
    "func.return"(%0) : (tensor<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept argmax_accept_1 {
            input: r#"func.func @argmax_nofold(%arg0: tensor<?x1xf32>) -> tensor<1xi32> {
  %0 = tosa.argmax %arg0 {axis = 0 : i32}: (tensor<?x1xf32>) -> tensor<1xi32>
  return %0 : tensor<1xi32>
}
"#,
            custom: r#"module {
  func.func @argmax_nofold(%arg0: tensor<?x1xf32>) -> tensor<1xi32> {
    %0 = tosa.argmax %arg0 {axis = 0 : i32} : (tensor<?x1xf32>) -> tensor<1xi32>
    return %0 : tensor<1xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x1xf32>) -> tensor<1xi32>, sym_name = "argmax_nofold"}> ({
  ^bb0(%arg0: tensor<?x1xf32>):
    %0 = "tosa.argmax"(%arg0) <{axis = 0 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<?x1xf32>) -> tensor<1xi32>
    "func.return"(%0) : (tensor<1xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept argmax_accept_2 {
            input: r#"func.func @test_argmax_fold_i64_index(%arg0: tensor<1xi8>) -> tensor<i64> {
  %0 = tosa.argmax %arg0 {axis = 0 : i32} : (tensor<1xi8>) -> tensor<i64>
  return %0 : tensor<i64>
}
"#,
            custom: r#"module {
  func.func @test_argmax_fold_i64_index(%arg0: tensor<1xi8>) -> tensor<i64> {
    %0 = tosa.argmax %arg0 {axis = 0 : i32} : (tensor<1xi8>) -> tensor<i64>
    return %0 : tensor<i64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi8>) -> tensor<i64>, sym_name = "test_argmax_fold_i64_index"}> ({
  ^bb0(%arg0: tensor<1xi8>):
    %0 = "tosa.argmax"(%arg0) <{axis = 0 : i32, nan_mode = #tosa.nan_mode<PROPAGATE>}> : (tensor<1xi8>) -> tensor<i64>
    "func.return"(%0) : (tensor<i64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
