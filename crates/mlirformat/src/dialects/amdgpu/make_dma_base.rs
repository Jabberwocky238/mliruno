#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.make_dma_base`: Pair of based addresses used when moving tiles between LDS and global memory.
///
/// This operation creates a pair of addresses that will be used by tensor_load_to_lds
/// and tensor_store_from_lds.
///
/// The global and LDS indices must be non-negative and in-bounds for the
/// corresponding dimensions of their memrefs.
///
/// This operation creates a value corresponding to the tensor descriptor (D#) group 0
/// found in TensorLoadToLDSOp and TensorStoreFromLDSOp in the rocdl dialect.
///
/// For example:
///
/// ```mlir
///   %base = amdgpu.make_dma_base %global[%idx0, %idx1], %lds[%idx2, %idx3] : memref<64x64xi32>, memref<64x64xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
///   %descriptor = amdgpu.make_dma_descriptor %base globalSize [2, 2] globalStride [2, 1] sharedSize [2, 2] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
///   amdgpu.tensor_load_to_lds %descriptor : !amdgpu.tdm_descriptor
/// ```
///
/// to
///
/// ```mlir
///   // pseudo-code
///   %global_base = llvm.extractvalue %global_memref[1]
///   %global_address = llvm.get_element_ptr ...
///
///   %lds_base = llvm.extractvalue %lds_memref[1]
///   %lds_address = llvm.get_element_ptr ...
///
///   // Definition of %base
///   %undef = llvm.mlir.undef : vector<4xi32>
///   %v0 = llvm.insertelement %15, %undef[0] : vector<4xi32>
///   %v1 = llvm.insertelement %lds_address, %v0[1] : vector<4xi32>
///   %v2 = llvm.insertelement %global_address_low, %v1[2] : vector<4xi32>
///   %base = llvm.insertelement %global_address_high, %v2[3] : vector<4xi32>
///
///   rocdl.tensor.load.to.lds %base, %dgroup1, %dgroup2, %dgroup3 cachepolicy 0 : vector<4xi32>, vector<8xi32>
/// ```
///
/// These tensor DMA operations were introduced in gfx1250.
#[mlir::op("amdgpu.make_dma_base", format = "$global `[` $global_indices `]` `,` $lds `[` $lds_indices `]` attr-dict `:` type($global) `,` type($lds) `->` qualified(type($base))", results(base), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects())]
pub struct MakeDmaBaseOp<'a> {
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
    #[dtype(strip = "amdgpu.tdm_base")]
    pub base: Type<'a>,
}
