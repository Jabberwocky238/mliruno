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
#[mlir::op("spirv.Transpose", format = "$matrix attr-dict `:` type($matrix) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TransposeOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    pub matrix_ty: Type<'a>,
    pub result: Type<'a>,
}
