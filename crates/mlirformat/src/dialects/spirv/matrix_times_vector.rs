#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.MatrixTimesVector`: Linear-algebraic Matrix X Vector.
///
/// Result Type must be a vector of floating-point type.
///
/// Matrix must be an OpTypeMatrix whose Column Type is Result Type.
///
/// Vector must be a vector with the same Component Type as the Component Type in Result Type. Its number of components must equal the number of columns in Matrix.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.MatrixTimesVector %matrix, %vector :
///     !spirv.matrix<3 x vector<2xf32>>, vector<3xf32> -> vector<2xf32>
/// ```
#[mlir::op(
    "spirv.MatrixTimesVector",
    verifier,
    format = "$matrix `,` $vector attr-dict `:` type($matrix) `,` type($vector) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Any,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "matrix" = Tp::Dialect("spirv.matrix"),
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
        "all of {matrix, result} have same element type" = Same(
            What::Elem,
            &[
                "matrix",
                "result"
            ]
        ),
        "all of {vector, result} have same element type" = Same(
            What::Elem,
            &[
                "vector",
                "result"
            ]
        )
    )
)]
pub struct MatrixTimesVectorOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[slot(vector_ty)]
    pub vector: ValueId,
    pub matrix_ty: Type<'a>,
    pub vector_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for MatrixTimesVectorOp<'a> {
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
        reject_verify matrixtimesvector_reject_verify_0 {
            input: r#"func.func @matrix_times_vector_row_mismatch(%arg0: !spirv.matrix<4 x vector<3xf32>>, %arg1: vector<4xf32>) {
  %result = spirv.MatrixTimesVector %arg0, %arg1 : !spirv.matrix<4 x vector<3xf32>>, vector<4xf32> -> vector<4xf32>
  return
}
"#,
            error: r#"'spirv.MatrixTimesVector' op failed to verify that matrix rows count matches result elements count"#,
        }
        reject_verify matrixtimesvector_reject_verify_1 {
            input: r#"func.func @matrix_times_vector_column_mismatch(%arg0: !spirv.matrix<4 x vector<3xf32>>, %arg1: vector<3xf32>) {
  %result = spirv.MatrixTimesVector %arg0, %arg1 : !spirv.matrix<4 x vector<3xf32>>, vector<3xf32> -> vector<3xf32>
  return
}
"#,
            error: r#"'spirv.MatrixTimesVector' op failed to verify that matrix columns count matches vector elements count"#,
        }
    }
}
