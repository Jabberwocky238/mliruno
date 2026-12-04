#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.amx.tile_store`: tile store operation
///
/// Stores a tile to memory defined by a `base` and `indices`, with the
/// shape defined by the 2-dim vector type of the value.
/// The tile's rows are written contiguously to the buffer starting at
/// the `base`. For each tile row, the `base` is incremented by `stride`
/// number of elements.
///
/// The tile is stored using the following indexing scheme:
///
/// ```text
/// for row in enumerate(tile_rows):
///   mem_row = base[i0, i1, ..., iN + row * stride]
///   for col in enumerate(tile_cols):
///     mem_row[col] = tile[row, col]
/// ```
///
/// If the `stride` is not provided, then the `base` buffer must be at least
/// 2-dimensional, and the `stride` is automatically inferred and corresponds
/// to the stride of the buffer's second innermost dimension.
///
/// The operation is eventually lowered into the "tilestored" instruction
/// with the corresponding tile configuration.
///
/// Example:
///
/// ```mlir
///   // Tile store to a 2-D memref with implicit stride.
///   x86.amx.tile_store %arg1[%c0, %c0], %0 : memref<?x?xi8>, !x86.amx.tile<16x64xi8>
///
///   // Tile store to a 1-D memref with explicit stride.
///   x86.amx.tile_store %arg1[%c0], %0, %stride : memref<?xi8>, !x86.amx.tile<16x64xi8>
/// ```
#[mlir::op("x86.amx.tile_store", format = "$base `[` $indices `]` `,` $val (`,` $stride^)?attr-dict `:` type($base) `,` qualified(type($val))", traits(AttrSizedOperandSegments, X86IntrinsicOp), effects(write(operand = 0)))]
pub struct TileStoreOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(val_ty)]
    pub val: ValueId,
    #[slot(stride_ty)]
    pub stride: Vec<ValueId>,
    pub base_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(strip = "x86.amx.tile")]
    pub val_ty: Type<'a>,
    #[dtype(is = index)]
    pub stride_ty: Type<'a>,
}
