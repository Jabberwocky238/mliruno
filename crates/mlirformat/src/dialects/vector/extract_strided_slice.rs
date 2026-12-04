#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.extract_strided_slice`: extract_strided_slice operation
///
/// Takes an n-D vector, k-D `offsets` integer array attribute, a k-sized
/// `sizes` integer array attribute, a k-sized `strides` integer array
/// attribute and extracts the n-D subvector at the proper offset.
///
/// At the moment strides must contain only 1s.
///
/// Returns an n-D vector where the first k-D dimensions match the `sizes`
/// attribute. The returned subvector contains the elements starting at offset
/// `offsets` and ending at `offsets + sizes`.
///
/// Example:
///
/// ```mlir
/// %1 = vector.extract_strided_slice %0
///     {offsets = [0, 2], sizes = [2, 4], strides = [1, 1]}:
///   vector<4x8x16xf32> to vector<2x4x16xf32>
///
/// // TODO: Evolve to a range form syntax similar to:
/// %1 = vector.extract_strided_slice %0[0:2:1][2:4:1]
///   vector<4x8x16xf32> to vector<2x4x16xf32>
/// ```
///
/// TODO: Implement support for poison indices.
#[mlir::op("vector.extract_strided_slice", format = "$source attr-dict `:` type($source) `to` qualified(type($result))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct ExtractStridedSliceOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub offsets: Attribute<'a>,
    pub sizes: Attribute<'a>,
    pub strides: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}
