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
#[mlir::op(
    "amdgpu.global_load_async_to_lds",
    verifier,
    format = "$src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` (`,` $mask^)? attr-dict `:` $transferType `,` type($src) `,` type($dst)",
    traits(AttrSizedOperandSegments),
    effects(
        read(operand = 0),
        write(operand = 2)
    ),
    ods("transferType" = C::Type(None)),
    types(
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "srcIndices" = Tp::Index,
        "dst" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dstIndices" = Tp::Index,
        "mask" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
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

impl<'a> crate::VerifyOp<'a> for GlobalLoadAsyncToLDSOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
                return Err(alloc::format!("expected {rank} source indices, got {n}"));
            }
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 2, 3) {
                return Err(alloc::format!("expected {rank} destination indices, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_load_async_to_lds_accept_0 {
            input: r#"func.func @global_load_async_to_lds_true_mask(%src: memref<16xf32, #gpu.address_space<global>>, %dst: memref<16xf32, #gpu.address_space<workgroup>>) {
  %c0 = arith.constant 0 : index
  %true = arith.constant true
  amdgpu.global_load_async_to_lds %src[%c0], %dst[%c0], %true
    : f32, memref<16xf32, #gpu.address_space<global>>,
      memref<16xf32, #gpu.address_space<workgroup>>
  func.return
}
"#,
            custom: r#"module {
  func.func @global_load_async_to_lds_true_mask(%arg0: memref<16xf32, #gpu.address_space<global>>, %arg1: memref<16xf32, #gpu.address_space<workgroup>>) {
    %c0 = arith.constant 0 : index
    %true = arith.constant true
    amdgpu.global_load_async_to_lds %arg0[%c0], %arg1[%c0], %true : f32, memref<16xf32, #gpu.address_space<global>>, memref<16xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16xf32, #gpu.address_space<global>>, memref<16xf32, #gpu.address_space<workgroup>>) -> (), sym_name = "global_load_async_to_lds_true_mask"}> ({
  ^bb0(%arg0: memref<16xf32, #gpu.address_space<global>>, %arg1: memref<16xf32, #gpu.address_space<workgroup>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = true}> : () -> i1
    "amdgpu.global_load_async_to_lds"(%arg0, %0, %arg1, %0, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, transferType = f32}> : (memref<16xf32, #gpu.address_space<global>>, index, memref<16xf32, #gpu.address_space<workgroup>>, index, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_async_to_lds_accept_1 {
            input: r#"func.func @global_load_async_to_lds_false_mask(%src: memref<16xf32, #gpu.address_space<global>>, %dst: memref<16xf32, #gpu.address_space<workgroup>>) {
  %c0 = arith.constant 0 : index
  %false = arith.constant false
  amdgpu.global_load_async_to_lds %src[%c0], %dst[%c0], %false
    : f32, memref<16xf32, #gpu.address_space<global>>,
      memref<16xf32, #gpu.address_space<workgroup>>
  func.return
}
"#,
            custom: r#"module {
  func.func @global_load_async_to_lds_false_mask(%arg0: memref<16xf32, #gpu.address_space<global>>, %arg1: memref<16xf32, #gpu.address_space<workgroup>>) {
    %c0 = arith.constant 0 : index
    %false = arith.constant false
    amdgpu.global_load_async_to_lds %arg0[%c0], %arg1[%c0], %false : f32, memref<16xf32, #gpu.address_space<global>>, memref<16xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16xf32, #gpu.address_space<global>>, memref<16xf32, #gpu.address_space<workgroup>>) -> (), sym_name = "global_load_async_to_lds_false_mask"}> ({
  ^bb0(%arg0: memref<16xf32, #gpu.address_space<global>>, %arg1: memref<16xf32, #gpu.address_space<workgroup>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = false}> : () -> i1
    "amdgpu.global_load_async_to_lds"(%arg0, %0, %arg1, %0, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, transferType = f32}> : (memref<16xf32, #gpu.address_space<global>>, index, memref<16xf32, #gpu.address_space<workgroup>>, index, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_async_to_lds_accept_2 {
            input: r#"func.func @global_load_async_to_lds_b8(
    %global : memref<128x72xi8, #gpu.address_space<global>>) {
  %c0 = arith.constant 0 : index
  %alloc = memref.alloc() : memref<64x64xi8, #gpu.address_space<workgroup>>
  amdgpu.global_load_async_to_lds %global[%c0, %c0], %alloc[%c0, %c0]
    : i8, memref<128x72xi8, #gpu.address_space<global>>,
      memref<64x64xi8, #gpu.address_space<workgroup>>
  func.return
}
"#,
            custom: r#"module {
  func.func @global_load_async_to_lds_b8(%arg0: memref<128x72xi8, #gpu.address_space<global>>) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<64x64xi8, #gpu.address_space<workgroup>>
    amdgpu.global_load_async_to_lds %arg0[%c0, %c0], %alloc[%c0, %c0] : i8, memref<128x72xi8, #gpu.address_space<global>>, memref<64x64xi8, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x72xi8, #gpu.address_space<global>>) -> (), sym_name = "global_load_async_to_lds_b8"}> ({
  ^bb0(%arg0: memref<128x72xi8, #gpu.address_space<global>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<64x64xi8, #gpu.address_space<workgroup>>
    "amdgpu.global_load_async_to_lds"(%arg0, %0, %0, %1, %0, %0) <{operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>, transferType = i8}> : (memref<128x72xi8, #gpu.address_space<global>>, index, index, memref<64x64xi8, #gpu.address_space<workgroup>>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_async_to_lds_cover_0 {
            input: r#"func.func @global_load_async_to_lds_0d(%mem1 : memref<f32, #gpu.address_space<global>>, %smem1 : memref<f32, #gpu.address_space<workgroup>>) {
  amdgpu.global_load_async_to_lds %mem1[], %smem1[]
    : f32, memref<f32, #gpu.address_space<global>>,
      memref<f32, #gpu.address_space<workgroup>>
  func.return
}
"#,
            custom: r#"module {
  func.func @global_load_async_to_lds_0d(%arg0: memref<f32, #gpu.address_space<global>>, %arg1: memref<f32, #gpu.address_space<workgroup>>) {
    amdgpu.global_load_async_to_lds %arg0[], %arg1[] : f32, memref<f32, #gpu.address_space<global>>, memref<f32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32, #gpu.address_space<global>>, memref<f32, #gpu.address_space<workgroup>>) -> (), sym_name = "global_load_async_to_lds_0d"}> ({
  ^bb0(%arg0: memref<f32, #gpu.address_space<global>>, %arg1: memref<f32, #gpu.address_space<workgroup>>):
    "amdgpu.global_load_async_to_lds"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 0, 1, 0, 0>, transferType = f32}> : (memref<f32, #gpu.address_space<global>>, memref<f32, #gpu.address_space<workgroup>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
