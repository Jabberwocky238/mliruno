#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.global_load_async_to_lds`: MLIR wrapper for async global load to lds instructions
///
/// AMDGPU wrapper for `global.load.async.to.lds` instructions, which performs
/// asynchronous load of data from global memory into LDS while bypassing VGPRs.
///
/// * `$src`: global memory memref to read from (global addrspace only, no fat buffer).
/// * `$srcIndices`: indices into `$src` for this thread's global read location.
///   These indices must be non-negative and in-bounds.
/// * `$dst`: LDS memref to write to (workgroup addrspace).
/// * `$dstIndices`: indices into `$dst` for this thread's LDS write location.
///   These indices must be non-negative and in-bounds when `$mask` is not
///   provided. When `$mask` is provided, the destination indices are not
///   guaranteed to be in-bounds because masked-off lanes may carry invalid
///   destination indices.
/// * `$transferType`: type of data to be transferred. Must be 8, 32, 64 or 128 bit scalar
///  or vector type.
/// * `$mask`: optional per-thread mask. When false, the thread's LDS write
///   is masked off. The global read still occurs for all threads regardless of mask.
///
/// Note: only supported on gfx1250 and later.
///
/// Examples:
/// ```mlir
///   amdgpu.global_load_async_to_lds %src[%i, %j], %dst[%k, %l]
///     : f32, memref<128x64xf32, #gpu.address_space<global>>,
///       memref<64x64xf32, #gpu.address_space<workgroup>>
///
///   amdgpu.global_load_async_to_lds %src[%i, %j], %dst[%k, %l]
///     : vector<4xf32>, memref<128x64xf32, #gpu.address_space<global>>,
///       memref<64x64xf32, #gpu.address_space<workgroup>>
///
///   amdgpu.global_load_async_to_lds %src[%i], %dst[%j]
///     : i8, memref<512xi8, #gpu.address_space<global>>,
///       memref<256xi8, #gpu.address_space<workgroup>>
/// ```
#[mlir::op("amdgpu.global_load_async_to_lds", format = "$src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` (`,` $mask^)? attr-dict `:` $transferType `,` type($src) `,` type($dst)", traits(AttrSizedOperandSegments), effects(read(operand = 0), write(operand = 2)), ods("transferType" = C::Type(None)))]
pub struct GlobalLoadAsyncToLDSOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(dst_indices_ty, name = "dstIndices")]
    pub dst_indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    #[attr(name = "transferType")]
    pub transfer_type: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    pub dst_ty: Type<'a>,
    #[dtype(is = index)]
    pub dst_indices_ty: Type<'a>,
    #[dtype(is = i1)]
    pub mask_ty: Type<'a>,
}
