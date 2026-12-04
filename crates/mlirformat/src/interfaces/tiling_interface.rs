//! `TilingInterface`

use super::*;

// As upstream's `mlir/Interfaces/TilingInterface.td` defines it.

/// This interface allows operations to expose information needed to tile them.
///
/// The intent of this interface is to separate the generation of the loop
/// structure (and constructs used for it) from the information needed from
/// the operation to be able to tile them. As a result an implementation of
/// the tiling algorithm (like `scf::tileUsingSCF`) can generate the inter-tile
/// loop structure, and call into the methods of the interface to be able to
/// tile any operation that implements the interface.
///
/// This interface is also meant to help with "tile and fuse", i.e. the process
/// of fusing a producer with a consumer by
///   a) Tiling the consumer
///   b) Based on the tile of the producer used by the tiled consumer,
///      materialize the tiled implementation of a producer to generate that
///      tile (and use it immediately in the consumer)
/// You could also fuse a consumer with a producer by
///   a) Tiling the producer
///   b) Based on the tile produced, materialize the tiled implementation of
///      a consumer that uses this tile.
/// Note that the tile and fuse does not make any calculation on whether it
/// is "profitable to do this", but simply provides a mechansim to implement
/// the transformation when such a fusion is needed by the caller.
///
/// For any operation to be tilable, an operation has to implement the
/// following two methods (see description below)
///   - `getLoopIteratorTypes`
///   - `getIterationDomain`
///   - `getTiledImplementation`
///   - `getResultTilePosition`
///
/// For an operation to be "tiled and fused" with its (already tiled) consumer,
/// an operation has to implement the following additional method (see
/// description below):
///   - `generateResultTileValue`
///   - `getIterationDomainTileFromResultTile`
///
/// For an operation to be "tiled and fused" with its (already tiled) producer,
/// an operation has to implement the following additional methods (see
/// description below):
///   - `getTiledImplementationFromOperandTiles`
///   - `getIterationDomainTileFromOperandTiles`.
///
/// `getTiledImplementation`, `generateResultTileValue`,
/// `getTiledImplementationFromOperandTiles` and
/// `getIterationDomainTileFromOperandTiles` each have a second, overloaded form
/// taking an extra `ArrayRef<InnerTileAlignment>` caller hint (see
/// `InnerTileAlignment` in TilingInterface.h). The hint-bearing overload
/// defaults to forwarding to the hint-less one, so only ops that opt in consult
/// it. Because the two forms share a source name, an implementer that defines
/// only the hint-less overload hides the inherited defaulted one (C++ name
/// hiding) and fails to compile when the interface forwards to it.
///
pub trait TilingInterface<'a>: Op<'a> {
    /// Returns a list of iterator types that describe the number of loops.
    ///
    fn get_loop_iterator_types<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<IteratorType>;

    /// Indicates whether it is possible to fuse this operation with the given
    /// result slice. This method is not allowed to generate any IR.
    ///
    fn is_op_fusable_with_consumer_slice<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, result_number: u32, offsets: &[Ofr], sizes: &[Ofr]) -> bool;

    /// Indicates whether it is possible to fuse this operation with the given
    /// list of operand slices. This method is not allowed to generate any IR.
    ///
    fn is_op_fusable_with_producer_slices<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operand_numbers: &[u32], all_offsets: &[Vec<Ofr>], all_sizes: &[Vec<Ofr>]) -> bool;
}
