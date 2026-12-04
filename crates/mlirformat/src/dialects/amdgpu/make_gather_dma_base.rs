#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.make_gather_dma_base`: Pair of based addresses used when moving tiles between LDS and global memory.
///
/// This operation creates a pair of addresses that will be used by `tensor_load_to_lds`
/// and `tensor_store_from_lds`.
///
/// The global and LDS indices must be non-negative and in-bounds for the
/// corresponding dimensions of their memrefs.
///
/// This operation creates a value corresponding to the tensor descriptor (D#) group 0
/// found in TensorLoadToLDSOp and TensorStoreFromLDSOp in the rocdl dialect.
///
/// Unlike `make_dma_base`, this operation returns `!amdgpu.tdm_gather_base<$element_type, $index_type>`
/// which is only compatible with `make_gather_dma_descriptor`. Using the descriptor returned
/// by `make_gather_dma_descriptor` will set the `tensor_load_to_lds` and `tensor_store_from_lds` to gather mode.
///
/// ```mlir
///   %base = amdgpu.make_gather_dma_base %global[%idx0, %idx1], %lds[%idx2, %idx3] : memref<64x64xi32>, memref<64x64xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i16>
///   // %indices : i16
///   %descriptor = amdgpu.make_gather_dma_descriptor %base[%indices] globalSize [2, 2] globalStride [2, 1] sharedSize [2, 2] : !amdgpu.tdm_gather_base<i32, i16>, i16 -> !amdgpu.tdm_descriptor
///   amdgpu.tensor_load_to_lds %descriptor : !amdgpu.tdm_descriptor
/// ```
#[mlir::op("amdgpu.make_gather_dma_base", format = "$global `[` $global_indices `]` `,` $lds `[` $lds_indices `]` attr-dict `:` type($global) `,` type($lds) `->` qualified(type($base))", results(base), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects())]
pub struct MakeGatherDmaBaseOp<'a> {
    #[slot(global_ty)]
    pub global: ValueId,
    #[slot(global_indices_ty)]
    pub global_indices: Vec<ValueId>,
    #[slot(lds_ty)]
    pub lds: ValueId,
    #[slot(lds_indices_ty)]
    pub lds_indices: Vec<ValueId>,
    pub global_ty: Type<'a>,
    #[dtype(is = index)]
    pub global_indices_ty: Type<'a>,
    pub lds_ty: Type<'a>,
    #[dtype(is = index)]
    pub lds_indices_ty: Type<'a>,
    #[dtype(strip = "amdgpu.tdm_gather_base")]
    pub base: Type<'a>,
}
