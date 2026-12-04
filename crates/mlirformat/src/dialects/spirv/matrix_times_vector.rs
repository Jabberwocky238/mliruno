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
#[mlir::op("spirv.MatrixTimesVector", format = "$matrix `,` $vector attr-dict `:` type($matrix) `,` type($vector) `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Any, K::Vector], results = [K::Vector]))]
pub struct MatrixTimesVectorOp<'a> {
    #[slot(matrix_ty)]
    pub matrix: ValueId,
    #[slot(vector_ty)]
    pub vector: ValueId,
    pub matrix_ty: Type<'a>,
    pub vector_ty: Type<'a>,
    pub result: Type<'a>,
}
