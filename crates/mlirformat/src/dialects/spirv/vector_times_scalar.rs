#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.VectorTimesScalar`: Scale a floating-point vector.
///
/// Result Type must be a vector of floating-point type.
///
///  The type of Vector must be the same as Result Type. Each component of
/// Vector is multiplied by Scalar.
///
/// Scalar must have the same type as the Component Type in Result Type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.VectorTimesScalar %vector, %scalar : vector<4xf32>
/// ```
#[mlir::op("spirv.VectorTimesScalar", format = "$vector `,` $scalar attr-dict `:` `(` qualified(type($vector)) `,` qualified(type($scalar)) `)` `->` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Any], results = [K::Vector]))]
pub struct VectorTimesScalarOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(scalar_ty)]
    pub scalar: ValueId,
    pub vector_ty: Type<'a>,
    pub scalar_ty: Type<'a>,
    pub result: Type<'a>,
}
