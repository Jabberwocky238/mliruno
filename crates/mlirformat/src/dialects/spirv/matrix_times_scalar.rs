#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.MatrixTimesScalar`: Scale a floating-point matrix.
///
/// Result Type must be a matrix type with a float component type.
///
/// The type of Matrix must be the same as Result Type. Each component in
/// each column in Matrix is multiplied by Scalar.
///
/// Scalar must have the same type as the Component Type in Result Type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.MatrixTimesScalar %matrix, %scalar :
/// !spirv.matrix<3 x vector<3xf32>>, f32 -> !spirv.matrix<3 x vector<3xf32>>
///
/// ```
#[mlir::op(
    "spirv.MatrixTimesScalar",
    verifier,
    format = "$matrix `,` $scalar attr-dict `:` type($matrix) `,` type($scalar)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "matrix" = Tp::Or(&[
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.coopmatrix")
        ]),
        "scalar" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::Or(&[
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.coopmatrix")
        ])
    ),
    matches(
        "all of {matrix, result} have same type" = Same(
            What::Type,
            &[
                "matrix",
                "result"
            ]
        ),
        "all of {matrix, scalar} have same element type" = Same(
            What::Elem,
            &[
                "matrix",
                "scalar"
            ]
        )
    )
)]
pub struct MatrixTimesScalarOp<'a> {
    #[slot(result)]
    pub matrix: ValueId,
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    pub scalar_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for MatrixTimesScalarOp<'a> {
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
        reject_verify matrixtimesscalar_reject_verify_0 {
            input: r#"func.func @input_type_mismatch(%arg0 : !spirv.matrix<3 x vector<3xf32>>, %arg1 : f16) {
  %result = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.matrix<3 x vector<3xf32>>, f16
  return
}
"#,
            error: r#"'spirv.MatrixTimesScalar' op failed to verify that all of {matrix, scalar} have same element type"#,
        }
        reject_verify matrixtimesscalar_reject_verify_1 {
            input: r#"func.func @input_type_mismatch(%arg0 : !spirv.matrix<3 x vector<3xf32>>, %arg1 : f64) {
  %result = spirv.MatrixTimesScalar %arg0, %arg1 : !spirv.matrix<3 x vector<3xf32>>, f64
  return
}
"#,
            error: r#"'spirv.MatrixTimesScalar' op failed to verify that all of {matrix, scalar} have same element type"#,
        }
    }
}
