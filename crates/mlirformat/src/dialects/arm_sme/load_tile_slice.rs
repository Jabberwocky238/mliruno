#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.load_tile_slice`: Tile slice load and update operation
///
/// Loads a 1D tile slice from memory into a 2D SME "virtual tile". The tile
/// slice is defined by the dimension of the 2D scalable vector type pointed by
/// the index. A tile slice index describes where in the input tile the tile
/// slice is loaded to. An optional tile slice layout attribute specifies
/// whether the tile slice being loaded at the given index is horizontal
/// (default) or vertical. The updated tile is returned as the result.
///
/// The slice of memory read is defined by a base and indices and must be
/// contiguous. The memref must be either rank 1 or rank 2, have dynamic
/// dimensions since the operation is scalable, and the element type must be a
/// scalar that matches the element type of the result.
///
/// The provided `mask` is used to specify which elements of the tile slice
/// will be loaded.
///
/// Example 1: Load a vector<[16]xi8> tile slice from memory into tile horizontally (default) at given index.
/// ```mlir
/// %tile_update = arm_sme.load_tile_slice %base[%c0], %mask, %tile, %tile_slice_index : memref<?x?xi8>, vector<[16]xi1>, vector<[16]x[16]xi8>
/// ```
///
/// Example 2: Load a vector<[4]xf32> tile slice from memory into tile vertically at given index.
/// ```mlir
/// %tile_update = arm_sme.load_tile_slice %base[%c0], %mask, %tile, %tile_slice_index layout<vertical> : memref<?x?xf32>, vector<[4]xi1>, vector<[4]x[4]xf32>
/// ```
///
/// Example 3: Load a vector<[1]xi128> tile slice from memory into tile vertically at given index.
/// ```mlir
/// %tile_update = arm_sme.load_tile_slice %base[%c0], %mask, %tile, %tile_slice_index layout<vertical> : memref<?x?xi128>, vector<[1]xi1>, vector<[1]x[1]xi128>
/// ```
#[mlir::op("arm_sme.load_tile_slice", format = "$base `[` $indices `]` `,` $mask `,` $tile `,` $tile_slice_index (`layout` `` $layout^)? attr-dict `:` type($base) `,` type($mask) `,` type($result)", results(result), effects(read(operand = 0)), ods("layout" = C::DialectCases("arm_sme.layout", Pick::OneOf(&["horizontal", "vertical"]))))]
pub struct LoadTileSliceOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(result)]
    pub tile: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub tile_slice_index_ty: Type<'a>,
    pub result: Type<'a>,
}
