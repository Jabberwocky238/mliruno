#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.amx.tile_load`: tile load operation
///
/// Loads a tile from memory defined by a `base` and `indices`, with the
/// shape defined by the 2-dim vector type of the result.
/// The tile's rows are populated by reading contiguous elements starting
/// at the `base`. For each tile row, the `base` is incremented by `stride`
/// number of elements.
///
/// The tile is loaded using the following indexing scheme:
///
/// ```text
/// for row in enumerate(tile_rows):
///   mem_row = base[i0, i1, ..., iN + row * stride]
///   for col in enumerate(tile_cols):
///     tile[row, col] = mem_row[col]
/// ```
///
/// If the `stride` is not provided, then the `base` buffer must be at least
/// 2-dimensional, and the `stride` is automatically inferred and corresponds
/// to the stride of the buffer's second innermost dimension.
///
/// The operation is eventually lowered into the "tileloadd" instruction
/// with the corresponding tile configuration.
///
/// With the write memory effect, each `x86.amx.tile_load` operation serves as
/// a compilation hint to use a separate tile register.
///
/// Example:
///
/// ```mlir
///   // Tile load from a 2-D memref with implicit stride.
///   %0 = x86.amx.tile_load %arg0[%c0, %c0] : memref<?x?xi8> into !x86.amx.tile<16x64xi8>
///
///   // Tile load from a 1-D memref with explicit stride.
///   %0 = x86.amx.tile_load %arg0[%c0], %stride : memref<?xi8> into !x86.amx.tile<16x64xi8>
/// ```
#[mlir::op("x86.amx.tile_load", format = "$base `[` $indices `]` (`,` $stride^)? attr-dict`:` type($base) `into` qualified(type($res))", results(res), traits(AttrSizedOperandSegments, X86IntrinsicOp), effects(write(op), read(operand = 0)))]
pub struct TileLoadOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(stride_ty)]
    pub stride: Vec<ValueId>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub stride_ty: Type<'a>,
    #[dtype(strip = "x86.amx.tile")]
    pub res: Type<'a>,
}
