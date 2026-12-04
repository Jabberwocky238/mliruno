#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sme.tile_store`: Tile store operation
///
/// Stores a 2D SME "virtual tile" to memory defined by a base and indices,
/// with the shape defined by the 2D scalable vector type of the tile being
/// stored. An optional tile slice layout attribute specifies whether the
/// slices of the tile being stored are horizontal (default) or vertical. The
/// slice of memory must be contiguous. The memref must be either rank 1 or
/// rank 2 with dynamic dimensions, since the operation is scalable, and the
/// element type must be a scalar that matches the element type of the result.
///
/// An optional `mask` may be provided, the shape of which corresponds to the
/// `tile`, and selects which elements of the tile will be stored.
///
/// Example 1: Store an 8-bit element ZA tile with horizontal (default) layout to memory (ZA0.B).
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0] : vector<[16]x[16]xi8>, memref<?x?xi8>
/// ```
///
/// Example 2: Store a FP 32-bit element ZA tile with vertical layout to memory.
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0] layout<vertical> : vector<[4]x[4]xf32>, memref<?x?xf32>
/// ```
///
/// Example 3: Store a 128-bit element ZA tile with horizontal (default) layout to memory.
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0] layout<horizontal> : vector<[1]x[1]xi128>, memref<?x?xi128>
/// ```
///
/// Example 4: Masked store a int 32-bit element ZA tile with vertical layout to memory.
/// ```mlir
/// arm_sme.tile_store %tile, %base[%c0, %c0], %mask layout<vertical> : vector<[4]x[4]xf32>, memref<?x?xf32>
/// ```
#[mlir::op("arm_sme.tile_store", format = "$valueToStore `,` $base `[` $indices `]` (`,` $mask^)? (`layout` `` $layout^)?attr-dict `:` type($base) `,` type($valueToStore)", traits(AttrSizedOperandSegments), effects(write(operand = 1)), ods("layout" = C::DialectCases("arm_sme.layout", Pick::OneOf(&["horizontal", "vertical"]))))]
pub struct TileStoreOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    #[attr(dialect = "arm_sme.layout", default = "<horizontal>")]
    pub layout: Option<Attribute<'a>>,
    pub value_to_store_ty: Type<'a>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(i1 = value_to_store_ty)]
    pub mask_ty: Vec<Type<'a>>,
}
