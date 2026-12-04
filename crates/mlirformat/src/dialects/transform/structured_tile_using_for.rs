#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Indicates that the given `target` op should be tiled with the given sizes.
/// This transform generates a loop nest with a smaller ("tiled") target
/// operation in its body. Currently limited to LinalgOps.
///
/// Tile sizes may be known at transformation time, in which case they are
/// expected to be provided in the `static_size` attribute, or not, in which
/// case the tile value must be computed by the payload IR and the handle to the
/// operation computing it must be provided through `dynamic_sizes`. When the
/// sizes are not known statically, the corresponding entry in the
/// `static_sizes` attribute must be set to `ShapedType::kDynamic`. Only
/// the dynamic sizes must be provided in `dynamic_sizes`, i.e., there should
/// be as many handles as `ShapedType::kDynamic` values in the
/// `static_sizes` attribute. A static size of `0` indicates that the dimension
/// should not be tiled. No loop will be generated for such dimensions. If all
/// tile sizes are `0`, this transform is effectively a no-op.
///
/// This op returns handles to the tiled op (in the generated loop nest) and the
/// generated loops. The number of loops is the number of tile sizes that are
/// statically known to be non-zero.
///
/// #### Return modes
///
/// On success, the resulting handles are associated with co-indexed lists of
/// tiled operations and loops around them.
///
/// This operation only supports Linalg ops and produces a silenceable failure
/// if the input contains any non-Linalg ops. The ops preceding it in the list
/// associated with the `target` handle will have been tiled.
///
/// This operation produces a silenceable failure if the `dynamic_sizes` handles
/// are associated with lists of payload operations of a size different than
/// that of the list associated with the `target` handle.
///
/// If the internal implementation of tiling for any of the operations fails,
/// produces a definite failure.
///
/// The optional `inner_tile_alignments` attribute forwards a per-dimension
/// `InnerTileAlignment` hint to the tiling driver for pack/unpack tiling.
/// These are only used to hint alignment or equality between the pack/unpack
/// operations inner tile sizes, and the loop tile sizes. No other operation
/// needs them.
#[mlir::op("transform.structured.tile_using_for", format = "$target `tile_sizes` custom<DynamicIndexList>( $dynamic_sizes, $static_sizes, $scalable_sizes) (`interchange` `=` $interchange^)? (`inner_tile_alignments` `=` custom<InnerTileAlignmentArray>($inner_tile_alignments)^)? attr-dict `:` functional-type($target $dynamic_sizes, $tiled_linalg_op $loops)", results(tiled_linalg_op, loops))]
pub struct TileUsingForOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_sizes_ty)]
    pub dynamic_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_sizes: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub interchange: Option<Attribute<'a>>,
    #[attr(dense = "i1", default = "{}", optional)]
    pub scalable_sizes: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub inner_tile_alignments: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub dynamic_sizes_ty: Vec<Type<'a>>,
    pub tiled_linalg_op: Type<'a>,
    pub loops: Vec<Type<'a>>,
}
