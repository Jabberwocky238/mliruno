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
#[mlir::op("spirv.MatrixTimesScalar", format = "$matrix `,` $scalar attr-dict `:` type($matrix) `,` type($scalar)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct MatrixTimesScalarOp<'a> {
    #[slot(result)]
    pub matrix: ValueId,
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    pub scalar_ty: Type<'a>,
    pub result: Type<'a>,
}
