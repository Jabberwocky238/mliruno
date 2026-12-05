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
#[mlir::op(
    "amdgpu.make_dma_base",
    verifier,
    format = "$global `[` $global_indices `]` `,` $lds `[` $lds_indices `]` attr-dict `:` type($global) `,` type($lds) `->` qualified(type($base))",
    results(base),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "global" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "global_indices" = Tp::Index,
        "lds" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "lds_indices" = Tp::Index,
        "base" = Tp::Dialect("amdgpu.tdm_base")
    ),
    matches("all of {global, lds} have same element type" = Same(
        What::Elem,
        &[
            "global",
            "lds"
        ]
    ))
)]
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

impl<'a> crate::VerifyOp<'a> for MakeDmaBaseOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("expected {rank} global indices, got {n}"));
            }
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 2, 3) {
                return Err(alloc::format!("expected {rank} lds indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept make_dma_base_accept_0 {
            input: r#"func.func @make_dma_base(%idx: index, %mem: memref<8xi32, #gpu.address_space<global>>, %smem: memref<8xi32,#gpu.address_space<workgroup>>) -> (!amdgpu.tdm_base<i32>) {








  %0 = amdgpu.make_dma_base %mem[%idx], %smem[%idx] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>

  func.return %0 : !amdgpu.tdm_base<i32>
}
"#,
            custom: r#"module {
  func.func @make_dma_base(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_base<i32> {
    %0 = amdgpu.make_dma_base %arg1[%arg0], %arg2[%arg0] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
    return %0 : !amdgpu.tdm_base<i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_base<i32>, sym_name = "make_dma_base"}> ({
  ^bb0(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>):
    %0 = "amdgpu.make_dma_base"(%arg1, %arg0, %arg2, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (memref<8xi32, #gpu.address_space<global>>, index, memref<8xi32, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_base<i32>
    "func.return"(%0) : (!amdgpu.tdm_base<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_base_accept_1 {
            input: r#"#gpu_lds_addrspace = #gpu.address_space<workgroup>
#gpu_global_addrspace = #gpu.address_space<global>

func.func @test_make_dma_base_nop(%mem: memref<64x128xf16, #gpu_global_addrspace>, %lds: memref<64x64xf16, #gpu_lds_addrspace>, %global_i: index, %global_j: index, %lds_i: index, %lds_j: index) -> !amdgpu.tdm_base<f16> {

  %base = amdgpu.make_dma_base %mem[%global_i, %global_j], %lds[%lds_i, %lds_j]
    : memref<64x128xf16, #gpu_global_addrspace>, memref<64x64xf16, #gpu_lds_addrspace> -> !amdgpu.tdm_base<f16>
  func.return %base : !amdgpu.tdm_base<f16>
}
"#,
            custom: r#"module {
  func.func @test_make_dma_base_nop(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index) -> !amdgpu.tdm_base<f16> {
    %0 = amdgpu.make_dma_base %arg0[%arg2, %arg3], %arg1[%arg4, %arg5] : memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<f16>
    return %0 : !amdgpu.tdm_base<f16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index) -> !amdgpu.tdm_base<f16>, sym_name = "test_make_dma_base_nop"}> ({
  ^bb0(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "amdgpu.make_dma_base"(%arg0, %arg2, %arg3, %arg1, %arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 2, 1, 2>}> : (memref<64x128xf16, #gpu.address_space<global>>, index, index, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.tdm_base<f16>
    "func.return"(%0) : (!amdgpu.tdm_base<f16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_dma_base_accept_2 {
            input: r#"#gpu_lds_addrspace = #gpu.address_space<workgroup>
#gpu_global_addrspace = #gpu.address_space<global>

func.func @test_make_dma_base_expand_shape(%mem: memref<64x128xf16, #gpu_global_addrspace>, %lds: memref<4096xf16, #gpu_lds_addrspace>, %global_i: index, %global_j: index, %lds_i: index, %lds_j: index) -> !amdgpu.tdm_base<f16> {

  %expand_lds = memref.expand_shape %lds [[0, 1]] output_shape [64, 64] : memref<4096xf16, #gpu_lds_addrspace> into memref<64x64xf16, #gpu_lds_addrspace>
  %base = amdgpu.make_dma_base %mem[%global_i, %global_j], %expand_lds[%lds_i, %lds_j]
    : memref<64x128xf16, #gpu_global_addrspace>, memref<64x64xf16, #gpu_lds_addrspace> -> !amdgpu.tdm_base<f16>
  func.return %base : !amdgpu.tdm_base<f16>
}
"#,
            custom: r#"module {
  func.func @test_make_dma_base_expand_shape(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<4096xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index) -> !amdgpu.tdm_base<f16> {
    %expand_shape = memref.expand_shape %arg1 [[0, 1]] output_shape [64, 64] : memref<4096xf16, #gpu.address_space<workgroup>> into memref<64x64xf16, #gpu.address_space<workgroup>>
    %0 = amdgpu.make_dma_base %arg0[%arg2, %arg3], %expand_shape[%arg4, %arg5] : memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<f16>
    return %0 : !amdgpu.tdm_base<f16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf16, #gpu.address_space<global>>, memref<4096xf16, #gpu.address_space<workgroup>>, index, index, index, index) -> !amdgpu.tdm_base<f16>, sym_name = "test_make_dma_base_expand_shape"}> ({
  ^bb0(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<4096xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "memref.expand_shape"(%arg1) <{reassociation = [[0, 1]], static_output_shape = array<i64: 64, 64>}> : (memref<4096xf16, #gpu.address_space<workgroup>>) -> memref<64x64xf16, #gpu.address_space<workgroup>>
    %1 = "amdgpu.make_dma_base"(%arg0, %arg2, %arg3, %0, %arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 2, 1, 2>}> : (memref<64x128xf16, #gpu.address_space<global>>, index, index, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.tdm_base<f16>
    "func.return"(%1) : (!amdgpu.tdm_base<f16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify make_dma_base_reject_verify_3 {
            input: r#"func.func @amdgpu.make_dma_base.invalid_element_types(%idx: index, %mem: memref<8xi7, #gpu.address_space<global>>, %smem: memref<8xi7,#gpu.address_space<workgroup>>) -> (!amdgpu.tdm_base<i7>) {
  %0 = amdgpu.make_dma_base %mem[%idx], %smem[%idx] : memref<8xi7, #gpu.address_space<global>>, memref<8xi7, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i7>
  return %0 : !amdgpu.tdm_base<i7>
}
"#,
            error: r#"'amdgpu.make_dma_base' op element type must be 1, 2, 4, or 8 bytes long but type was 7 bits long."#,
        }
        reject_verify make_dma_base_reject_verify_4 {
            input: r#"func.func @amdgpu.make_dma_base.invalid_element_types(%idx: index, %mem: memref<8xi32, #gpu.address_space<global>>, %smem: memref<8xf32,#gpu.address_space<workgroup>>) -> (!amdgpu.tdm_base<i32>) {
  %0 = amdgpu.make_dma_base %mem[%idx], %smem[%idx] : memref<8xi32, #gpu.address_space<global>>, memref<8xf32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
  return %0 : !amdgpu.tdm_base<i32>
}
"#,
            error: r#"'amdgpu.make_dma_base' op failed to verify that all of {global, lds} have same element type"#,
        }
        reject_verify make_dma_base_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_base<i32>, sym_name = "make_dma_base"}> ({
  ^bb0(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>):
    %0 = "amdgpu.make_dma_base"(%arg1, %arg2, %arg0) <{operandSegmentSizes = array<i32: 1, 0, 1, 1>}> : (memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_base<i32>
    "func.return"(%0) : (!amdgpu.tdm_base<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.make_dma_base' op expected 1 global indices, got 0"#,
        }
        reject_verify make_dma_base_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_base<i32>, sym_name = "make_dma_base"}> ({
  ^bb0(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>):
    %0 = "amdgpu.make_dma_base"(%arg1, %arg0, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (memref<8xi32, #gpu.address_space<global>>, index, memref<8xi32, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_base<i32>
    "func.return"(%0) : (!amdgpu.tdm_base<i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.make_dma_base' op expected 1 lds indices, got 0"#,
        }
    }
}
