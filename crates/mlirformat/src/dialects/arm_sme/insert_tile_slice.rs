#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.insert_tile_slice`: Insert 1-D scalable vector into slice of 2-D tile
///
/// Inserts a 1-D scalable vector into a slice of a 2-D scalable vector tile at
/// the given index. The type of the 1-D scalable vector to be inserted must
/// match the type of the tile slice. A tile slice is a 1-D vector of
/// horizontally or vertically contiguous elements within a ZA tile. The updated
/// tile is returned as the result.
///
/// An optional tile slice layout attribute specifies whether the tile slice is
/// horizontal (default) or vertical.
///
/// Example 1: Insert `vector<[16]xi8>` into tile horizontally at the given index.
/// ```mlir
/// %tile_update = arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] : vector<[16]xi8> into vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Insert `vector<[2]xf64>` into tile vertically at the given index.
/// ```mlir
/// %tile_update = arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] layout<vertical> : vector<[2]xf64> into vector<[2]x[2]xf64>
/// ```
#[mlir::op("arm_sme.insert_tile_slice", format = "$vector `,` $tile `[` $tile_slice_index `]` (`layout` `` $layout^)? attr-dict `:` type($vector) `into` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("layout" = C::DialectCases("arm_sme.layout", Pick::OneOf(&["horizontal", "vertical"]))), kinds(operands = [K::Vector, K::Any, K::Index]))]
pub struct InsertTileSliceOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(result)]
    pub tile: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub vector_ty: Type<'a>,
    #[dtype(is = index)]
    pub tile_slice_index_ty: Type<'a>,
    pub result: Type<'a>,
}
