#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.from_elements`: operation that defines a vector from scalar elements
///
/// This operation defines a vector from one or multiple scalar elements. The
/// scalar elements are arranged in row-major within the vector. The number of
/// elements must match the number of elements in the result type. All elements
/// must have the same type, which must match the element type of the result
/// vector type. Scalable vectors are not supported.
///
/// Examples:
///
/// ```mlir
/// // Define a 0-D vector.
/// %0 = vector.from_elements %f1 : vector<f32>
/// // [%f1]
///
/// // Define a 1-D vector.
/// %1 = vector.from_elements %f1, %f2 : vector<2xf32>
/// // [%f1, %f2]
///
/// // Define a 2-D vector.
/// %2 = vector.from_elements %f1, %f2, %f3, %f4, %f5, %f6 : vector<2x3xf32>
/// // [[%f1, %f2, %f3], [%f4, %f5, %f6]]
///
/// // Define a 3-D vector.
/// %3 = vector.from_elements %f1, %f2, %f3, %f4, %f5, %f6 : vector<3x1x2xf32>
/// // [[[%f1, %f2]], [[%f3, %f4]], [[%f5, %f6]]]
/// ```
#[mlir::op("vector.from_elements", format = "$elements attr-dict `:` type($dest)", results(dest), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Vector]))]
pub struct FromElementsOp<'a> {
    #[slot(elements_ty)]
    pub elements: Vec<ValueId>,
    #[dtype(el = dest)]
    pub elements_ty: Vec<Type<'a>>,
    pub dest: Type<'a>,
}
