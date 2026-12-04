#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.transpose_load`: MLIR wrapper for CDNA transpose Load instructions
///
/// The `amdgpu.transpose_load` op is a wrapper around the `ds_read_tr` instructions
/// on gfx9 and the `ds_load_tr` family of instructions on gfx1250.
///
/// The transpose load op represents a subgroup load from LDS memory,
/// where the subgroup of threads collectively reads a matrix from the source
/// memref, with each thread reading a vector of the matrix, and gets a transposed matrix
/// in as the result. That is, each thread reads a vector of the col-major matrix at different
/// indices, and the thread's read result is a vector of the corresponding row of the transposed
/// matrix.
///
/// This op is a direct wrapper around the ROCDL `ds_read_tr` family intrinsics on
/// gfx950 and the `ds_load_tr` family of instructions on gfx1250. Please refer
/// to the respective ISA documentation for more details about its exact semantics.
///
/// Format example:
/// ```text
/// %0 = amdgpu.transpose_load %src[%srcIndices] : memref<128x256xf16> -> vector<4xf16>
/// ```
/// Operands:
/// * `$src`: LDS memref to read from.
/// * `$srcIndices`: indices into `$src` to read from for this thread. Indices
///   must be non-negative and in-bounds for the corresponding dimension of
///   `$src`, matching the constraints of `memref.load`.
/// * `$result`: target register this transpose load instruction will write to.
///
/// Note: Lowering is only supported on gfx950 and gfx1250, with different
/// permitted load types.
#[mlir::op("amdgpu.transpose_load", format = "$src `[` $srcIndices `]` attr-dict `:` type($src) `->` type($result)", results(result), effects(read(operand = 0)))]
pub struct TransposeLoadOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    pub result: Type<'a>,
}
