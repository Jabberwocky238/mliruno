#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.VectorInsertDynamic`: Make a copy of a vector, with a single, variably selected, component     modified.
///
/// Result Type must be an OpTypeVector.
///
/// Vector must have the same type as Result Type and is the vector that the
/// non-written components are copied from.
///
/// Component is the value supplied for the component selected by Index. It
/// must have the same type as the type of components in Result Type.
///
/// Index must be a scalar integer. It is interpreted as a 0-based index of
/// which component to modify.
///
/// Behavior is undefined if Index's value is less than zero or greater than
/// or equal to the number of components in Vector.
///
/// #### Example:
///
/// ```mlir
/// %scalar = ... : f32
/// %2 = spirv.VectorInsertDynamic %scalar, %0[%1] : vector<8xf32>, i32
/// ```
#[mlir::op("spirv.VectorInsertDynamic", format = "$component `,` $vector `[` $index `]` attr-dict `:` type($vector) `,` type($index)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Any, K::Integer], results = [K::Vector]))]
pub struct VectorInsertDynamicOp<'a> {
    #[slot(result)]
    pub vector: ValueId,
    #[slot(component_ty)]
    pub component: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[dtype(el = result)]
    pub component_ty: Type<'a>,
    pub index_ty: Type<'a>,
    pub result: Type<'a>,
}
