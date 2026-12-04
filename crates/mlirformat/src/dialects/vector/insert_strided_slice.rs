#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.insert_strided_slice`: strided_slice operation
///
/// Takes a k-D valueToStore vector, an n-D destination vector (n >= k), n-sized
/// `offsets` integer array attribute, a k-sized `strides` integer array attribute
/// and inserts the k-D valueToStore vector as a strided subvector at the proper offset
/// into the n-D destination vector.
///
/// At the moment strides must contain only 1s.
///
/// Returns an n-D vector that is a copy of the n-D destination vector in which
/// the last k-D dimensions contain the k-D valueToStore vector elements strided at
/// the proper location as specified by the offsets.
///
/// Example:
///
/// ```mlir
/// %2 = vector.insert_strided_slice %0, %1
///     {offsets = [0, 0, 2], strides = [1, 1]}:
///   vector<2x4xf32> into vector<16x4x8xf32>
/// ```
#[mlir::op("vector.insert_strided_slice", format = "$valueToStore `,` $dest attr-dict `:` type($valueToStore) `into` type($dest)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector], results = [K::Vector]))]
pub struct InsertStridedSliceOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    pub offsets: Attribute<'a>,
    pub strides: Attribute<'a>,
    pub value_to_store_ty: Type<'a>,
    pub result: Type<'a>,
}
