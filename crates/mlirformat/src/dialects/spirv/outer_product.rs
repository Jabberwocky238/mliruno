#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.OuterProduct`: Linear-algebraic outer product of vector1 and vector2.
///
/// Result Type must be a Matrix Type whose Column Type is a vector of
/// floating-point type.
///
/// Vector1 must have the same type as the Column Type in Result Type.
///
/// Vector2 must be a vector with the same Component Type as the Component
/// Type in Result Type. Its number of components must equal the number of
/// columns in Result Type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.OuterProduct %vector1, %vector2 :
///     vector<3xf32>, vector<2xf32> -> !spirv.matrix<2 x vector<3xf32>>
/// ```
#[mlir::op(
    "spirv.OuterProduct",
    verifier,
    format = "$vector1 `,` $vector2 attr-dict `:` type($vector1) `,` type($vector2) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Vector,
        K::Vector
    ]),
    types(
        "vector1" = Tp::And(&[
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
        "vector2" = Tp::And(&[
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
        "result" = Tp::Dialect("spirv.matrix")
    ),
    matches("all of {vector1, vector2, result} have same element type" = Same(
        What::Elem,
        &[
            "vector1",
            "vector2",
            "result"
        ]
    ))
)]
pub struct OuterProductOp<'a> {
    #[slot(vector1_ty)]
    pub vector1: ValueId,
    #[slot(vector2_ty)]
    pub vector2: ValueId,
    pub vector1_ty: Type<'a>,
    pub vector2_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for OuterProductOp<'a> {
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
        reject_verify outerproduct_reject_verify_0 {
            input: r#"func.func @outer_product_element_type_mismatch(%arg0: vector<3xf16>, %arg1: vector<2xf16>) {
  %result = spirv.OuterProduct %arg0, %arg1 : vector<3xf16>, vector<2xf16> -> !spirv.matrix<2 x vector<3xf32>>
  return
}
"#,
            error: r#"'spirv.OuterProduct' op failed to verify that all of {vector1, vector2, result} have same element type"#,
        }
        reject_verify outerproduct_reject_verify_1 {
            input: r#"func.func @outer_product_vector1_result_row_mismatch(%arg0: vector<3xf32>, %arg1: vector<2xf32>) {
  %result = spirv.OuterProduct %arg0, %arg1 : vector<3xf32>, vector<2xf32> -> !spirv.matrix<2 x vector<4xf32>>
  return
}
"#,
            error: r#"'spirv.OuterProduct' op failed to verify that result rows count matches vector1 elements count"#,
        }
    }
}
