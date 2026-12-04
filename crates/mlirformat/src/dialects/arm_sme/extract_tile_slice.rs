#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.extract_tile_slice`: Extract 1-D scalable vector from slice of 2-D tile
///
/// Extracts a 1-D scalable slice from a 2-D scalable tile at the given index.
/// A tile slice is a 1-D vector of horizontally or vertically contiguous
/// elements within a ZA tile.
///
/// An optional tile slice layout attribute specifies whether the tile slice is
/// horizontal (default) or vertical.
///
/// Example 1: Extract `vector<[16]xi8>` from tile horizontally at the given index.
/// ```mlir
/// %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[16]xi8> from vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Extract `vector<[2]xf64>` from tile vertically at the given index.
/// ```mlir
/// %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] layout<vertical> : vector<[2]xf64> from vector<[2]x[2]xf64>
/// ```
#[mlir::op("arm_sme.extract_tile_slice", format = "$tile `[` $tile_slice_index `]` (`layout` `` $layout^)? attr-dict `:` type($result) `from` type($tile)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("layout" = C::DialectCases("arm_sme.layout", Pick::OneOf(&["horizontal", "vertical"]))), kinds(operands = [K::Any, K::Index], results = [K::Vector]))]
pub struct ExtractTileSliceOp<'a> {
    #[slot(tile_ty)]
    pub tile: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub tile_ty: Type<'a>,
    #[dtype(is = index)]
    pub tile_slice_index_ty: Type<'a>,
    pub result: Type<'a>,
}
