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
#[mlir::op("spirv.VectorTimesMatrix", format = "$vector `,` $matrix attr-dict `:` type($vector) `,` type($matrix) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Any], results = [K::Vector]))]
pub struct VectorTimesMatrixOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    pub vector_ty: Type<'a>,
    pub matrix_ty: Type<'a>,
    pub result: Type<'a>,
}
