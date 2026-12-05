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
#[mlir::op(
    "amdgpu.make_gather_dma_base",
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
        "base" = Tp::Dialect("amdgpu.tdm_gather_base")
    ),
    matches("all of {global, lds} have same element type" = Same(
        What::Elem,
        &[
            "global",
            "lds"
        ]
    ))
)]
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

impl<'a> crate::VerifyOp<'a> for MakeGatherDmaBaseOp<'a> {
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
        accept make_gather_dma_base_accept_0 {
            input: r#"#gpu_lds_addrspace = #gpu.address_space<workgroup>
#gpu_global_addrspace = #gpu.address_space<global>

func.func @test_make_gather_dma_base_nop(%mem: memref<64x128xf16, #gpu_global_addrspace>, %lds: memref<64x64xf16, #gpu_lds_addrspace>, %global_i: index, %global_j: index, %lds_i: index, %lds_j: index) -> !amdgpu.tdm_gather_base<f16, i16> {

  %base = amdgpu.make_gather_dma_base %mem[%global_i, %global_j], %lds[%lds_i, %lds_j]
    : memref<64x128xf16, #gpu_global_addrspace>, memref<64x64xf16, #gpu_lds_addrspace> -> !amdgpu.tdm_gather_base<f16, i16>
  func.return %base : !amdgpu.tdm_gather_base<f16, i16>
}
"#,
            custom: r#"module {
  func.func @test_make_gather_dma_base_nop(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index) -> !amdgpu.tdm_gather_base<f16, i16> {
    %0 = amdgpu.make_gather_dma_base %arg0[%arg2, %arg3], %arg1[%arg4, %arg5] : memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<f16, i16>
    return %0 : !amdgpu.tdm_gather_base<f16, i16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index) -> !amdgpu.tdm_gather_base<f16, i16>, sym_name = "test_make_gather_dma_base_nop"}> ({
  ^bb0(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "amdgpu.make_gather_dma_base"(%arg0, %arg2, %arg3, %arg1, %arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 2, 1, 2>}> : (memref<64x128xf16, #gpu.address_space<global>>, index, index, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.tdm_gather_base<f16, i16>
    "func.return"(%0) : (!amdgpu.tdm_gather_base<f16, i16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_gather_dma_base_accept_1 {
            input: r#"func.func @make_gather_dma_base(%idx: index, %mem: memref<8xi32, #gpu.address_space<global>>, %smem: memref<8xi32,#gpu.address_space<workgroup>>) -> (!amdgpu.tdm_gather_base<i32, i16>, !amdgpu.tdm_gather_base<i32, i32>) {




  %0 = amdgpu.make_gather_dma_base %mem[%idx], %smem[%idx] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i16>






  %1 = amdgpu.make_gather_dma_base %mem[%idx], %smem[%idx] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i32>

  func.return %0, %1 : !amdgpu.tdm_gather_base<i32,i16>, !amdgpu.tdm_gather_base<i32,i32>
}
"#,
            custom: r#"module {
  func.func @make_gather_dma_base(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>) -> (!amdgpu.tdm_gather_base<i32, i16>, !amdgpu.tdm_gather_base<i32, i32>) {
    %0 = amdgpu.make_gather_dma_base %arg1[%arg0], %arg2[%arg0] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i16>
    %1 = amdgpu.make_gather_dma_base %arg1[%arg0], %arg2[%arg0] : memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i32>
    return %0, %1 : !amdgpu.tdm_gather_base<i32, i16>, !amdgpu.tdm_gather_base<i32, i32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<8xi32, #gpu.address_space<global>>, memref<8xi32, #gpu.address_space<workgroup>>) -> (!amdgpu.tdm_gather_base<i32, i16>, !amdgpu.tdm_gather_base<i32, i32>), sym_name = "make_gather_dma_base"}> ({
  ^bb0(%arg0: index, %arg1: memref<8xi32, #gpu.address_space<global>>, %arg2: memref<8xi32, #gpu.address_space<workgroup>>):
    %0 = "amdgpu.make_gather_dma_base"(%arg1, %arg0, %arg2, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (memref<8xi32, #gpu.address_space<global>>, index, memref<8xi32, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_gather_base<i32, i16>
    %1 = "amdgpu.make_gather_dma_base"(%arg1, %arg0, %arg2, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> : (memref<8xi32, #gpu.address_space<global>>, index, memref<8xi32, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_gather_base<i32, i32>
    "func.return"(%0, %1) : (!amdgpu.tdm_gather_base<i32, i16>, !amdgpu.tdm_gather_base<i32, i32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept make_gather_dma_base_accept_2 {
            input: r#"#gpu_lds_addrspace = #gpu.address_space<workgroup>
#gpu_global_addrspace = #gpu.address_space<global>

func.func @test_make_gather_dma_base_collapse_shape(%mem: memref<64x128xf16, #gpu_global_addrspace>, %lds: memref<64x64xf16, #gpu_lds_addrspace>, %global_i: index, %global_j: index, %lds_idx: index) -> !amdgpu.tdm_gather_base<f16, i16> {

  %collapse_lds = memref.collapse_shape %lds [[0, 1]] : memref<64x64xf16, #gpu_lds_addrspace> into memref<4096xf16, #gpu_lds_addrspace>
  %base = amdgpu.make_gather_dma_base %mem[%global_i, %global_j], %collapse_lds[%lds_idx]
    : memref<64x128xf16, #gpu_global_addrspace>, memref<4096xf16, #gpu_lds_addrspace> -> !amdgpu.tdm_gather_base<f16, i16>
  func.return %base : !amdgpu.tdm_gather_base<f16, i16>
}
"#,
            custom: r#"module {
  func.func @test_make_gather_dma_base_collapse_shape(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index) -> !amdgpu.tdm_gather_base<f16, i16> {
    %collapse_shape = memref.collapse_shape %arg1 [[0, 1]] : memref<64x64xf16, #gpu.address_space<workgroup>> into memref<4096xf16, #gpu.address_space<workgroup>>
    %0 = amdgpu.make_gather_dma_base %arg0[%arg2, %arg3], %collapse_shape[%arg4] : memref<64x128xf16, #gpu.address_space<global>>, memref<4096xf16, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<f16, i16>
    return %0 : !amdgpu.tdm_gather_base<f16, i16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index, index) -> !amdgpu.tdm_gather_base<f16, i16>, sym_name = "test_make_gather_dma_base_collapse_shape"}> ({
  ^bb0(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index):
    %0 = "memref.collapse_shape"(%arg1) <{reassociation = [[0, 1]]}> : (memref<64x64xf16, #gpu.address_space<workgroup>>) -> memref<4096xf16, #gpu.address_space<workgroup>>
    %1 = "amdgpu.make_gather_dma_base"(%arg0, %arg2, %arg3, %0, %arg4) <{operandSegmentSizes = array<i32: 1, 2, 1, 1>}> : (memref<64x128xf16, #gpu.address_space<global>>, index, index, memref<4096xf16, #gpu.address_space<workgroup>>, index) -> !amdgpu.tdm_gather_base<f16, i16>
    "func.return"(%1) : (!amdgpu.tdm_gather_base<f16, i16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify make_gather_dma_base_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index) -> !amdgpu.tdm_gather_base<f16, i16>, sym_name = "test_make_gather_dma_base_nop"}> ({
  ^bb0(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "amdgpu.make_gather_dma_base"(%arg0, %arg1, %arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 0, 1, 2>}> : (memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index) -> !amdgpu.tdm_gather_base<f16, i16>
    "func.return"(%0) : (!amdgpu.tdm_gather_base<f16, i16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.make_gather_dma_base' op expected 2 global indices, got 0"#,
        }
        reject_verify make_gather_dma_base_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf16, #gpu.address_space<global>>, memref<64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index) -> !amdgpu.tdm_gather_base<f16, i16>, sym_name = "test_make_gather_dma_base_nop"}> ({
  ^bb0(%arg0: memref<64x128xf16, #gpu.address_space<global>>, %arg1: memref<64x64xf16, #gpu.address_space<workgroup>>, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "amdgpu.make_gather_dma_base"(%arg0, %arg2, %arg3, %arg1) <{operandSegmentSizes = array<i32: 1, 2, 1, 0>}> : (memref<64x128xf16, #gpu.address_space<global>>, index, index, memref<64x64xf16, #gpu.address_space<workgroup>>) -> !amdgpu.tdm_gather_base<f16, i16>
    "func.return"(%0) : (!amdgpu.tdm_gather_base<f16, i16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'amdgpu.make_gather_dma_base' op expected 2 lds indices, got 0"#,
        }
    }
}
