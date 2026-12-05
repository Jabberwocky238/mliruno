#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.VectorTimesMatrix`: Linear-algebraic Vector X Matrix.
///
/// Result Type must be a vector of floating-point type.
///
/// Vector must be a vector with the same Component Type as the Component
/// Type in Result Type. Its number of components must equal the number of
/// components in each column in Matrix.
///
/// Matrix must be a matrix with the same Component Type as the Component
/// Type in Result Type. Its number of columns must equal the number of
/// components in Result Type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.VectorTimesMatrix %vector, %matrix : vector<4xf32>, !spirv.matrix<4 x vector<4xf32>> -> vector<4xf32>
/// ```
#[mlir::op(
    "spirv.VectorTimesMatrix",
    verifier,
    format = "$vector `,` $matrix attr-dict `:` type($vector) `,` type($matrix) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Any
        ],
        results = [K::Vector]
    ),
    types(
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    3
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ]),
        "matrix" = Tp::Dialect("spirv.matrix"),
        "result" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    3
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ])
    ),
    matches(
        "all of {vector, result} have same element type" = Same(
            What::Elem,
            &[
                "vector",
                "result"
            ]
        ),
        "all of {matrix, result} have same element type" = Same(
            What::Elem,
            &[
                "matrix",
                "result"
            ]
        )
    )
)]
pub struct VectorTimesMatrixOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    pub vector_ty: Type<'a>,
    pub matrix_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for VectorTimesMatrixOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::matrix_ops(ssa, op)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify vectortimesmatrix_reject_verify_0 {
            input: r#"func.func @vector_times_matrix_vector_type_mismatch(%arg0: vector<3xf16>, %arg1: !spirv.matrix<4 x vector<3xf32>>) {
  %result = spirv.VectorTimesMatrix %arg0, %arg1 : vector<3xf16>, !spirv.matrix<4 x vector<3xf32>> -> vector<4xf32>
  return
}
"#,
            error: r#"'spirv.VectorTimesMatrix' op failed to verify that all of {vector, result} have same element type"#,
        }
        reject_verify vectortimesmatrix_reject_verify_1 {
            input: r#"func.func @vector_times_matrix_matrix_type_mismatch(%arg0: vector<3xf32>, %arg1: !spirv.matrix<4 x vector<3xf16>>) {
  %result = spirv.VectorTimesMatrix %arg0, %arg1 : vector<3xf32>, !spirv.matrix<4 x vector<3xf16>> -> vector<4xf32>
  return
}
"#,
            error: r#"'spirv.VectorTimesMatrix' op failed to verify that all of {matrix, result} have same element type"#,
        }
    }
}
