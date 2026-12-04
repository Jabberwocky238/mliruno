#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.gather_to_lds`: MLIR wrapper for CDNA Gather to LDS instructions
///
/// The `amdgpu.gather_to_lds` op is a wrapper around the `global_load_lds` instructions.
///
/// Operands:
/// * `$src`: global memory (including fat buffer) memref to read from.
/// * `$srcIndices`: indices into `$src` to read from for this thread.
///   These indices must be non-negative and in-bounds when `$src` is not a
///   fat raw buffer. Fat raw buffer sources permit out-of-bounds indices with
///   raw buffer semantics.
/// * `$dst`: LDS memory memref to write to.
/// * `$dstIndices`: base indices into `$dst` to write to for the subgroup of this thread.
///   These indices must be non-negative and in-bounds.
///   The elements gathered by the subgroup will be written contiguously in order of lane ID
///   starting at `$dst[$dstIndices]`. Byte-sized (ex. i8) or short-sized (ex. i16)
///   types will be zero-padded/extended to 32 bits before being written. 96-bit types
///   (ex. vector<3xf32>) will be zero-padded to 128 bits before being written. Only the
///   offsets held by lane 0 are used.
/// * `$transferType`: type of the data to be transferred by each thread. This is used to determine
///   the size of the data to be transferred and the number of threads in the subgroup.
///   The transfer type must be a scalar type or a vector type with a single element type.
/// * If `$async` is set, the compiler will not attempt to infer the
///   memory waits needed to ensure that the DMA operation has succeeded
///   before a load that might access the stored-to LDS is performed.
///   Instead, the `rocdl.asyncmark` and `rocdl.wait.asyncmark N`
///   operations must be used to explicitly indicate the desired completion
///   behavior. This enables more precise calculation of these waits at the
///   cost of requiring user management of asynchrony.
///
/// The `$dst`, along with its indices, points to the memory location the subgroup of this thread
/// will write to.
///
/// Note: only supported on gfx9 and gfx10.
#[mlir::op("amdgpu.gather_to_lds", format = "(`async` $async^)? $src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` attr-dict `:` $transferType `,` type($src) `,` type($dst)", traits(AttrSizedOperandSegments), effects(read(operand = 0), write(operand = 2)), ods("transferType" = C::Type(None), "async" = C::Unit))]
pub struct GatherToLDSOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(dst_indices_ty, name = "dstIndices")]
    pub dst_indices: Vec<ValueId>,
    #[attr(name = "transferType")]
    pub transfer_type: Attribute<'a>,
    #[attr(name = "async")]
    pub async_: bool,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    pub dst_ty: Type<'a>,
    #[dtype(is = index)]
    pub dst_indices_ty: Type<'a>,
}
