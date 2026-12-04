#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Tile a TilingInterface op to a tiled `scf.forall`.
///
/// Tiling is applied by either specifying `num_threads` or `tile_size`. If
/// `num_threads` is specified, then the tile size for each dimension `i` is
/// calculated dynamically via `ceilDiv(dimSize[i], num_threads[i])`.
/// `num_threads` and `tile_size` can be either static index attributes or
/// operation handles (or a mix thereof). Operation handles must be mapped to
/// exactly one op that has exactly one result of index type.
///
/// Static zero tile sizes indicate that the dimension is not tiled and can be
/// thought of as tiling by the full size of data.
///
/// It is the user's responsibility to ensure that `num_threads/tile_sizes` is
/// a valid tiling specification (i.e. that only tiles parallel dimensions,
/// e.g. in the Linalg case). If the dimension is not parallelizable, a warning
/// is issued to notify the user that the generated code is not safe to
/// parallelize.
///
/// If non-empty, the `mapping` is added as an attribute to the
/// resulting `scf.forall`.
///
/// Note: `tile_sizes` and `num_threads` are variadic. Each tile size/number of
/// threads can be an index attribute or a transform handle that is mapped to
/// exactly one payload op with exactly one index result.
///
/// #### Return modes
///
/// This operation ignores ops that do not implement the TilingInterface and
/// drops them in the return.
///
/// If all the operations referred to by the `target` handle tile
/// successfully, the transform succeeds.
/// Otherwise the transform produces a silenceable failure.
///
/// The two returned handles point to only the subset of successfully produced
/// tiled operations, which can all be empty.
///
/// These two returned handles point to:
///   - the tiled op that implements TilingInterface,
///   - the new scf.forall op.
///
/// #### Example using `num_threads`
///
/// ```text
/// %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1
///    : (!transform.any_op) -> !transform.any_op
/// %3:2 = transform.structured.tile_using_forall %0 num_threads [10, 20]
///    : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
/// ```
///
/// #### Example using `tile_sizes`
///
/// ```text
/// %0 = transform.structured.match ops{["linalg.matmul"]} in %arg1
///    : (!transform.any_op) -> !transform.any_op
/// %sz = transform.structured.match ...
/// %3:2 = transform.structured.tile_using_forall %0 tile_sizes [0, %sz, 20]
///    : (!transform.any_op, !transform.any_op) -> (!transform.any_op, !transform.any_op)
/// ```
#[mlir::op("transform.structured.tile_using_forall", format = "$target oilist( `num_threads` custom<PackedOrDynamicIndexList>($packed_num_threads, $num_threads, $static_num_threads) | `tile_sizes` custom<PackedOrDynamicIndexList>($packed_tile_sizes, $tile_sizes, $static_tile_sizes)) (`(` `mapping` `=` $mapping^ `)`)? attr-dict `:` functional-type($target $num_threads $tile_sizes $packed_num_threads $packed_tile_sizes, $tiled_op $forall_op)", results(tiled_op, forall_op))]
pub struct TileUsingForallOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(num_threads_ty)]
    pub num_threads: Vec<ValueId>,
    #[slot(tile_sizes_ty)]
    pub tile_sizes: Vec<ValueId>,
    #[slot(packed_num_threads_ty)]
    pub packed_num_threads: Vec<ValueId>,
    #[slot(packed_tile_sizes_ty)]
    pub packed_tile_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_num_threads: Option<Attribute<'a>>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_tile_sizes: Option<Attribute<'a>>,
    pub mapping: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub num_threads_ty: Vec<Type<'a>>,
    pub tile_sizes_ty: Vec<Type<'a>>,
    pub packed_num_threads_ty: Vec<Type<'a>>,
    pub packed_tile_sizes_ty: Vec<Type<'a>>,
    pub tiled_op: Type<'a>,
    pub forall_op: Type<'a>,
}
