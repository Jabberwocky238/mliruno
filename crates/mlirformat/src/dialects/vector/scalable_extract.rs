#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.scalable.extract`: extract subvector from scalable vector operation
///
/// Takes rank-1 source vector and a position `pos` within the source
/// vector, and extracts a subvector starting from that position.
///
/// The extraction position must be a multiple of the minimum size of the result
/// vector. For the operation to be well defined, the destination vector must
/// fit within the source vector from the specified position. Since the source
/// vector is scalable and its runtime length is unknown, the validity of the
/// operation can't be verified nor guaranteed at compile time.
///
/// Example:
///
/// ```mlir
/// %1 = vector.scalable.extract %0[8] : vector<4xf32> from vector<[8]xf32>
/// %3 = vector.scalable.extract %2[0] : vector<[4]xf32> from vector<[8]xf32>
/// ```
///
/// Invalid example:
/// ```mlir
/// %1 = vector.scalable.extract %0[5] : vector<4xf32> from vector<[16]xf32>
/// ```
#[mlir::op("vector.scalable.extract", format = "$source `[` $pos `]` attr-dict `:` type($result) `from` type($source)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("pos" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct ScalableExtractOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}
