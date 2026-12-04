#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.global_transpose_load`: MLIR wrapper for global memory transpose load instructions
///
/// The `amdgpu.global_transpose_load` op is a wrapper around the
/// `global_load_tr` family of instructions introduced in gfx1200.
///
/// Each thread reads a column of a matrix stored in global memory and receives
/// the corresponding row of the transposed matrix in its result register.
/// The subgroup collectively performs a transpose of the tile.
///
/// This op is a direct wrapper around the ROCDL `global.load.tr` family
/// intrinsics. Refer to the ISA manual for exact semantics.
///
/// Format example:
/// ```mlir
/// %0 = amdgpu.global_transpose_load %src[%i, %j]
///        : memref<128x256xf16, #gpu.address_space<global>> -> vector<8xf16>
/// ```
///
/// Operands:
/// * `$src`: Global address space memref to read from.
/// * `$srcIndices`: indices into `$src` for this thread. Indices must be
///   non-negative and in-bounds for the corresponding dimension of `$src`,
///   matching the constraints of `memref.load`.
/// * `$result`: register this transpose load instruction writes to.
///
/// Valid (element bits, num elements) pairs:
/// * (4, 16)  -> global_load_tr4_b64  (gfx1250+)
/// * (6, 16)  -> global_load_tr6_b96  (gfx1250+)
/// * (8, 8)   -> global_load_tr_b64   (gfx1200+)
/// * (16, 8)  -> global_load_tr_b128  (gfx1200+)
///
/// Note: 8-bit and 16-bit element lowering requires gfx1200+.
///       4-bit and 6-bit element lowering requires gfx1250+.
#[mlir::op("amdgpu.global_transpose_load", format = "$src `[` $srcIndices `]` attr-dict `:` type($src) `->` type($result)", results(result), effects(read(operand = 0)))]
pub struct GlobalTransposeLoadOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    pub result: Type<'a>,
}
