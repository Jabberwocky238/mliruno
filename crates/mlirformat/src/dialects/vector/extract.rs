#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.extract`: extract operation
///
/// Extracts an (n − k)-D result sub-vector from an n-D source vector at a
/// specified k-D position. When n = k, the result degenerates to a scalar
/// element.
///
/// Static and dynamic indices must be greater or equal to zero and less than
/// the size of the corresponding dimension. The result is undefined if any
/// index is out-of-bounds. The value `-1` represents a poison index, which
/// specifies that the extracted element is poison.
///
/// Example:
///
/// ```mlir
/// %1 = vector.extract %0[3]: vector<8x16xf32> from vector<4x8x16xf32>
/// %2 = vector.extract %0[2, 1, 3]: f32 from vector<4x8x16xf32>
/// %4 = vector.extract %0[%a, %b, %c]: f32 from vector<4x8x16xf32>
/// %5 = vector.extract %0[2, %b]: vector<16xf32> from vector<4x8x16xf32>
/// %6 = vector.extract %10[-1, %c]: f32 from vector<4x16xf32>
/// ```
#[mlir::op("vector.extract", format = "$source `` custom<DynamicIndexList>($dynamic_position, $static_position) attr-dict `:` type($result) `from` type($source)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("static_position" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct ExtractOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(dynamic_position_ty)]
    pub dynamic_position: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub static_position: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub dynamic_position_ty: Type<'a>,
    pub result: Type<'a>,
}
