#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.MatrixTimesMatrix`: Linear-algebraic multiply of LeftMatrix X RightMatrix.
///
/// Result Type must be an OpTypeMatrix whose Column Type is a vector of
/// floating-point type.
///
/// LeftMatrix must be a matrix whose Column Type is the same as the Column
/// Type in Result Type.
///
/// RightMatrix must be a matrix with the same Component Type as the
/// Component Type in Result Type. Its number of columns must equal the
/// number of columns in Result Type. Its columns must have the same number
/// of components as the number of columns in LeftMatrix.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.MatrixTimesMatrix %matrix_1, %matrix_2 :
///     !spirv.matrix<4 x vector<3xf32>>, !spirv.matrix<3 x vector<4xf32>> ->
///     !spirv.matrix<4 x vector<4xf32>>
/// ```
#[mlir::op(
    "spirv.MatrixTimesMatrix",
    verifier,
    format = "$leftmatrix `,` $rightmatrix attr-dict `:` type($leftmatrix) `,` type($rightmatrix) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "leftmatrix" = Tp::Dialect("spirv.matrix"),
        "rightmatrix" = Tp::Dialect("spirv.matrix"),
        "result" = Tp::Dialect("spirv.matrix")
    ),
    matches("all of {leftmatrix, rightmatrix, result} have same element type" = Same(
        What::Elem,
        &[
            "leftmatrix",
            "rightmatrix",
            "result"
        ]
    ))
)]
pub struct MatrixTimesMatrixOp<'a> {
    #[slot(leftmatrix_ty)]
    pub leftmatrix: ValueId,
    #[slot(rightmatrix_ty)]
    pub rightmatrix: ValueId,
    pub leftmatrix_ty: Type<'a>,
    pub rightmatrix_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for MatrixTimesMatrixOp<'a> {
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
        reject_verify matrixtimesmatrix_reject_verify_0 {
            input: r#"func.func @matrix_times_matrix_invalid_input_shape_1(%arg0 : !spirv.matrix<3 x vector<2xf32>>, %arg1 : !spirv.matrix<2 x vector<3xf32>>){
   %result = spirv.MatrixTimesMatrix %arg0, %arg1 : !spirv.matrix<3 x vector<2xf32>>, !spirv.matrix<2 x vector<3xf32>> -> !spirv.matrix<3 x vector<2xf32>>
   return
}
"#,
            error: r#"'spirv.MatrixTimesMatrix' op failed to verify that rightmatrix columns count matches result columns count"#,
        }
        reject_verify matrixtimesmatrix_reject_verify_1 {
            input: r#"func.func @matrix_times_matrix_invalid_input_shape_2(%arg0 : !spirv.matrix<3 x vector<2xf32>>, %arg1 : !spirv.matrix<2 x vector<3xf32>>){
   %result = spirv.MatrixTimesMatrix %arg0, %arg1 : !spirv.matrix<3 x vector<2xf32>>, !spirv.matrix<2 x vector<3xf32>> -> !spirv.matrix<2 x vector<3xf32>>
   return
}
"#,
            error: r#"'spirv.MatrixTimesMatrix' op failed to verify that leftmatrix rows count matches result rows count"#,
        }
    }
}
