#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.VectorExtractDynamic`: Extract a single, dynamically selected, component of a vector.
///
/// Result Type must be a scalar type.
///
/// Vector must have a type OpTypeVector whose Component Type is Result
/// Type.
///
/// Index must be a scalar integer. It is interpreted as a 0-based index of
/// which component of Vector to extract.
///
/// Behavior is undefined if Index's value is less than zero or greater than
/// or equal to the number of components in Vector.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```text
/// %2 = spirv.VectorExtractDynamic %0[%1] : vector<8xf32>, i32
/// ```
#[mlir::op("spirv.VectorExtractDynamic", format = "$vector `[` $index `]` attr-dict `:` type($vector) `,` type($index)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Integer]))]
pub struct VectorExtractDynamicOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub vector_ty: Type<'a>,
    pub index_ty: Type<'a>,
    #[dtype(el = vector_ty)]
    pub result: Type<'a>,
}
