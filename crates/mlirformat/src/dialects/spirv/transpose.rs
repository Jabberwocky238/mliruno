#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Transpose`: Transpose a matrix.
///
/// Result Type must be an OpTypeMatrix.
///
/// Matrix must be an object of type OpTypeMatrix. The number of columns and
/// the column size of Matrix must be the reverse of those in Result Type.
/// The types of the scalar components in Matrix and Result Type must be the
/// same.
///
/// Matrix must have of type of OpTypeMatrix.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.Transpose %matrix: !spirv.matrix<2 x vector<3xf32>> ->
/// !spirv.matrix<3 x vector<2xf32>>
/// ```
#[mlir::op(
    "spirv.Transpose",
    verifier,
    format = "$matrix attr-dict `:` type($matrix) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "matrix" = Tp::Dialect("spirv.matrix"),
        "result" = Tp::Dialect("spirv.matrix")
    ),
    matches("all of {matrix, result} have same element type" = Same(
        What::Elem,
        &[
            "matrix",
            "result"
        ]
    ))
)]
pub struct TransposeOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    pub matrix_ty: Type<'a>,
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for TransposeOp<'a> {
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
        reject_verify transpose_reject_verify_0 {
            input: r#"func.func @transpose_op_type_mismatch(%arg0 : !spirv.matrix<3 x vector<4xf32>>) {
   %result = spirv.Transpose %arg0 : !spirv.matrix<3 x vector<4xf32>> -> !spirv.matrix<4 x vector<3xf16>>
   return
}
"#,
            error: r#"'spirv.Transpose' op failed to verify that all of {matrix, result} have same element type"#,
        }
        reject_verify transpose_reject_verify_1 {
            input: r#"func.func @transpose_op_shape_mismatch_1(%arg0 : !spirv.matrix<3 x vector<4xf32>>) {
   %result = spirv.Transpose %arg0 : !spirv.matrix<3 x vector<4xf32>> -> !spirv.matrix<3 x vector<3xf32>>
   return
}
"#,
            error: r#"'spirv.Transpose' op failed to verify that matrix rows count matches result columns count"#,
        }
    }
}
