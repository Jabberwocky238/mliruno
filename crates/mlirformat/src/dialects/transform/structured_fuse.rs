#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Tiles the operations pointed to by the target handle and fuses their
/// producers greedily using the options provided as attributes. Tile sizes
/// and loop interchange permutation can be provided as either static
/// attributes or dynamic values (transform parameters or payload handles).
///
/// Additionally, tile sizes can also be provided as a single handle containing
/// variadic number of values. In that case, the number of loops generated is
/// determined at runtime from the number of values in the packed handle.
/// For each target, created loops are appended to the single return handle in
/// the same order as the target operations.
///
/// If `apply_cleanup` is true then slice canonicalization is applied between
/// fusion steps. If `use_forall` is true then tiling method generates a
/// `scf.forall` loop instead of `scf.for` loops.
///
/// The optional `inner_tile_alignments` attribute forwards a per-dimension
/// `InnerTileAlignment` hint to the tiling driver for pack/unpack tiling.
/// These are only used to hint alignment or equality between the pack/unpack
/// operations inner tile sizes, and the loop tile sizes. No other operation
/// needs them.
#[mlir::op("transform.structured.fuse", format = "$target oilist( `tile_sizes` custom<PackedOrDynamicIndexList>($packed_tile_sizes, $tile_sizes, $static_tile_sizes) | `interchange` custom<DynamicIndexList>($tile_interchange, $static_tile_interchange) ) (`inner_tile_alignments` `=` custom<InnerTileAlignmentArray>($inner_tile_alignments)^)? attr-dict `:` functional-type($target $tile_sizes $tile_interchange $packed_tile_sizes, $transformed $loops)", results(transformed, loops))]
pub struct FuseOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(tile_sizes_ty)]
    pub tile_sizes: Vec<ValueId>,
    #[slot(tile_interchange_ty)]
    pub tile_interchange: Vec<ValueId>,
    #[slot(packed_tile_sizes_ty)]
    pub packed_tile_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_tile_sizes: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_tile_interchange: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub inner_tile_alignments: Option<Attribute<'a>>,
    pub apply_cleanup: bool,
    pub use_forall: bool,
    pub target_ty: Type<'a>,
    pub tile_sizes_ty: Vec<Type<'a>>,
    pub tile_interchange_ty: Vec<Type<'a>>,
    pub packed_tile_sizes_ty: Vec<Type<'a>>,
    pub transformed: Type<'a>,
    pub loops: Vec<Type<'a>>,
}
