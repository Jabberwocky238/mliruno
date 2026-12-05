#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from nvgpu.gen.rs ----

/// `nvgpu.device_async_copy`: device-side asynchronous copy
///
/// The `nvgpu.device_async_copy` op initiates an asynchronous copy operation of
/// elements from source (global memory) to the destination (shared memory)
/// without blocking the thread. The async copy is added to a group.
///
/// This op is meant to be used with `nvgpu.device_async_create_group` and
/// `nvgpu.device_async_wait` to synchronize copies as explained in those ops
/// descriptions.
///
/// `bypassL1` attribute is hint to the hardware to bypass the L1 cache during
/// async copy, this hint may be ignored by the hardware.
///
/// `dstElements` attribute is the total number of elements written to
/// destination (shared memory).
///
/// `srcElements` argument is the total number of elements read from
/// source (global memory).
///
/// `srcElements` is an optional argument and when present the op only reads
/// `srcElements` number of elements from the source (global memory) and zero fills
/// the rest of the elements in the destination (shared memory).
///
/// In order to do a copy and wait for the result we need the following
/// combination:
/// ```text
/// // copy 1.
/// %cp1 = nvgpu.device_async_copy %A[%c0], %B[%c0], 4 :memref<16xf32> to memref<16xf32, 3>
/// // copy 2.
/// %cp2 = nvgpu.device_async_copy %C[%c0], %D[%c0], 4 : memref<16xf32> to memref<16xf32, 3>
/// // group 1 contains copy 1 and copy 2.
/// %token1 = nvgpu.device_async_create_group %cp1, %cp2
/// // copy 3.
/// %cp3 = nvgpu.device_async_copy %E[%c0], %F[%c0], 4 : memref<16xf32> to memref<16xf32, 3>
/// // group 2 contains copy 3.
/// %token2 = nvgpu.device_async_create_group %cp3
/// // after the wait copy 1 and copy 2 are complete.
/// nvgpu.device_async_wait %token1
/// // after the wait copy 3 is complete.
/// nvgpu.device_async_wait %token2
/// ```
///
/// Example:
///
/// ```mlir
/// %0 = nvgpu.device_async_copy %src[%c0, %c0], %dst[%c0, %c0, %c0], 4 :
///   memref<4x5xf32> to memref<2x7x5xf32, 3>
/// ```
#[mlir::op(
    "nvgpu.device_async_copy",
    verifier,
    format = "$src `[` $srcIndices `]` `,` $dst `[` $dstIndices `]` `,` $dstElements (`,` $srcElements^)? attr-dict `:` type($src) `to` type($dst)",
    results(async_token),
    traits(AttrSizedOperandSegments),
    effects(
        write(operand = 0),
        read(operand = 2)
    ),
    ods(
        "dstElements" = C::Index,
        "bypassL1" = C::Unit
    ),
    types(
        "dst" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dstIndices" = Tp::Index,
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "srcIndices" = Tp::Index,
        "srcElements" = Tp::Index,
        "asyncToken" = Tp::Dialect("nvgpu.device.async.token")
    )
)]
pub struct DeviceAsyncCopyOp<'a> {
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(dst_indices_ty, name = "dstIndices")]
    pub dst_indices: Vec<ValueId>,
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(src_indices_ty, name = "srcIndices")]
    pub src_indices: Vec<ValueId>,
    #[slot(src_elements_ty, name = "srcElements")]
    pub src_elements: Vec<ValueId>,
    #[attr(name = "dstElements", int = "index")]
    pub dst_elements: Attribute<'a>,
    #[attr(name = "bypassL1")]
    pub bypass_l1: bool,
    pub dst_ty: Type<'a>,
    #[dtype(is = index)]
    pub dst_indices_ty: Type<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub src_elements_ty: Type<'a>,
    #[dtype(is = "!nvgpu.device.async.token")]
    pub async_token: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for DeviceAsyncCopyOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 2, 3) {
                return Err(alloc::format!("expected {rank} source indices, got {n}"));
            }
            if let Some((rank, n)) = crate::op::index_count_mismatch(ssa, op, 0, 1) {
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
        accept device_async_copy_accept_0 {
            input: r#"func.func @fold_nvgpu_device_async_copy_zero_sub_idx(%gmem_memref_3d : memref<2x128x768xf16>, %idx_1 : index, %idx_2 : index, %idx_3 : index) {
  %c0 = arith.constant 0 : index
  %smem_memref_4d = memref.alloc() : memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
  %gmem_memref_subview_2d = memref.subview %gmem_memref_3d[%idx_1, %idx_2, %idx_3] [1, 1, 8] [1, 1, 1] : memref<2x128x768xf16> to memref<1x8xf16, strided<[98304, 1], offset: ?>>
  %async_token = nvgpu.device_async_copy %gmem_memref_subview_2d[%c0, %c0], %smem_memref_4d[%c0, %c0, %c0, %c0], 8 {bypassL1} : memref<1x8xf16, strided<[98304, 1], offset: ?>> to memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
  return
}
"#,
            custom: r#"module {
  func.func @fold_nvgpu_device_async_copy_zero_sub_idx(%arg0: memref<2x128x768xf16>, %arg1: index, %arg2: index, %arg3: index) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    %subview = memref.subview %arg0[%arg1, %arg2, %arg3] [1, 1, 8] [1, 1, 1] : memref<2x128x768xf16> to memref<1x8xf16, strided<[98304, 1], offset: ?>>
    %0 = nvgpu.device_async_copy %subview[%c0, %c0], %alloc[%c0, %c0, %c0, %c0], 8 {bypassL1} : memref<1x8xf16, strided<[98304, 1], offset: ?>> to memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x128x768xf16>, index, index, index) -> (), sym_name = "fold_nvgpu_device_async_copy_zero_sub_idx"}> ({
  ^bb0(%arg0: memref<2x128x768xf16>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    %2 = "memref.subview"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 3, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 1, 1, 8>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x128x768xf16>, index, index, index) -> memref<1x8xf16, strided<[98304, 1], offset: ?>>
    %3 = "nvgpu.device_async_copy"(%1, %0, %0, %0, %0, %2, %0, %0) <{bypassL1, dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 4, 1, 2, 0>}> : (memref<5x1x64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index, memref<1x8xf16, strided<[98304, 1], offset: ?>>, index, index) -> !nvgpu.device.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept device_async_copy_accept_1 {
            input: r#"func.func @fold_src_nvgpu_device_async_copy(%gmem_memref_3d : memref<2x128x768xf16>, %src_idx_0 : index, %src_idx_1 : index, %src_idx_2 : index, %src_sub_idx_0 : index, %src_sub_idx_1 : index) {
  %c0 = arith.constant 0 : index
  %smem_memref_4d = memref.alloc() : memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
  %gmem_memref_subview_2d = memref.subview %gmem_memref_3d[%src_idx_0, %src_idx_1, %src_idx_2] [1, 1, 8] [1, 1, 1] : memref<2x128x768xf16> to memref<1x8xf16, strided<[98304, 1], offset: ?>>
  %async_token = nvgpu.device_async_copy %gmem_memref_subview_2d[%src_sub_idx_0, %src_sub_idx_1], %smem_memref_4d[%c0, %c0, %c0, %c0], 8 {bypassL1} : memref<1x8xf16, strided<[98304, 1], offset: ?>> to memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
  return
}
"#,
            custom: r#"module {
  func.func @fold_src_nvgpu_device_async_copy(%arg0: memref<2x128x768xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    %subview = memref.subview %arg0[%arg1, %arg2, %arg3] [1, 1, 8] [1, 1, 1] : memref<2x128x768xf16> to memref<1x8xf16, strided<[98304, 1], offset: ?>>
    %0 = nvgpu.device_async_copy %subview[%arg4, %arg5], %alloc[%c0, %c0, %c0, %c0], 8 {bypassL1} : memref<1x8xf16, strided<[98304, 1], offset: ?>> to memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x128x768xf16>, index, index, index, index, index) -> (), sym_name = "fold_src_nvgpu_device_async_copy"}> ({
  ^bb0(%arg0: memref<2x128x768xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    %2 = "memref.subview"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 3, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 1, 1, 8>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x128x768xf16>, index, index, index) -> memref<1x8xf16, strided<[98304, 1], offset: ?>>
    %3 = "nvgpu.device_async_copy"(%1, %0, %0, %0, %0, %2, %arg4, %arg5) <{bypassL1, dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 4, 1, 2, 0>}> : (memref<5x1x64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index, memref<1x8xf16, strided<[98304, 1], offset: ?>>, index, index) -> !nvgpu.device.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept device_async_copy_accept_2 {
            input: r#"func.func @abort_if_subview(%arg0: memref<128x128xf16>,
                               %ldRow: index, %ldCol: index,
                               %stRow: index, %stCol: index,
                               %fragRow: index, %fragCol :index)
                                -> vector<1x2xf16> {
  %shm = memref.alloc() : memref<128x32xf16, 3>
  %shmView = memref.subview %shm[0, 0][64, 32][1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>

  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 8
      : memref<128x128xf16> to memref<128x32xf16, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}

  %mat = nvgpu.ldmatrix %shmView[%fragRow, %fragCol] {numTiles = 1 : i32, transpose = false}
      : memref<64x32xf16, 3> -> vector<1x2xf16>

  return %mat: vector<1x2xf16>
}
"#,
            custom: r#"module {
  func.func @abort_if_subview(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index) -> vector<1x2xf16> {
    %alloc = memref.alloc() : memref<128x32xf16, 3>
    %subview = memref.subview %alloc[0, 0] [64, 32] [1, 1] : memref<128x32xf16, 3> to memref<64x32xf16, 3>
    %0 = nvgpu.device_async_copy %arg0[%arg1, %arg2], %alloc[%arg3, %arg4], 8 : memref<128x128xf16> to memref<128x32xf16, 3>
    %1 = nvgpu.device_async_create_group %0
    nvgpu.device_async_wait %1 {numGroups = 1 : i32}
    %2 = nvgpu.ldmatrix %subview[%arg5, %arg6] {numTiles = 1 : i32, transpose = false} : memref<64x32xf16, 3> -> vector<1x2xf16>
    return %2 : vector<1x2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128x128xf16>, index, index, index, index, index, index) -> vector<1x2xf16>, sym_name = "abort_if_subview"}> ({
  ^bb0(%arg0: memref<128x128xf16>, %arg1: index, %arg2: index, %arg3: index, %arg4: index, %arg5: index, %arg6: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x32xf16, 3>
    %1 = "memref.subview"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0, 0>, static_sizes = array<i64: 64, 32>, static_strides = array<i64: 1, 1>}> : (memref<128x32xf16, 3>) -> memref<64x32xf16, 3>
    %2 = "nvgpu.device_async_copy"(%0, %arg3, %arg4, %arg0, %arg1, %arg2) <{dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 2, 1, 2, 0>}> : (memref<128x32xf16, 3>, index, index, memref<128x128xf16>, index, index) -> !nvgpu.device.async.token
    %3 = "nvgpu.device_async_create_group"(%2) : (!nvgpu.device.async.token) -> !nvgpu.device.async.token
    "nvgpu.device_async_wait"(%3) <{numGroups = 1 : i32}> : (!nvgpu.device.async.token) -> ()
    %4 = "nvgpu.ldmatrix"(%1, %arg5, %arg6) <{numTiles = 1 : i32, transpose = false}> : (memref<64x32xf16, 3>, index, index) -> vector<1x2xf16>
    "func.return"(%4) : (vector<1x2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept device_async_copy_cover_0 {
            input: r#"!t = !transform.any_op
func.func @async_depth_2_peeled(%global: memref<?xf32>) {
  %c0 = arith.constant 0 : index
  %c98 = arith.constant 98 : index
  %c100 = arith.constant 100 : index
  %c4 = arith.constant 4 : index
  %shared = memref.alloc(%c100) : memref<?xf32, #gpu.address_space<workgroup>>
  %c0f = arith.constant 0.0 : f32
  scf.for %i = %c0 to %c98 step %c4 {
    %c96 = arith.constant 96 : index
    %cond = arith.cmpi slt, %i, %c96 : index
    %c2 = arith.constant 2 : index
    %read_size = arith.select %cond, %c4, %c2 : index
    %token = nvgpu.device_async_copy %global[%i], %shared[%i], 4, %read_size
      : memref<?xf32> to memref<?xf32, #gpu.address_space<workgroup>>
    nvgpu.device_async_wait %token
  }
  return
}
"#,
            custom: r#"module {
  func.func @async_depth_2_peeled(%arg0: memref<?xf32>) {
    %c0 = arith.constant 0 : index
    %c98 = arith.constant 98 : index
    %c100 = arith.constant 100 : index
    %c4 = arith.constant 4 : index
    %alloc = memref.alloc(%c100) : memref<?xf32, #gpu.address_space<workgroup>>
    %cst = arith.constant 0.000000e+00 : f32
    scf.for %arg1 = %c0 to %c98 step %c4 {
      %c96 = arith.constant 96 : index
      %0 = arith.cmpi slt, %arg1, %c96 : index
      %c2 = arith.constant 2 : index
      %1 = arith.select %0, %c4, %c2 : index
      %2 = nvgpu.device_async_copy %arg0[%arg1], %alloc[%arg1], 4, %1 : memref<?xf32> to memref<?xf32, #gpu.address_space<workgroup>>
      nvgpu.device_async_wait %2
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> (), sym_name = "async_depth_2_peeled"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 98 : index}> : () -> index
    %2 = "arith.constant"() <{value = 100 : index}> : () -> index
    %3 = "arith.constant"() <{value = 4 : index}> : () -> index
    %4 = "memref.alloc"(%2) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32, #gpu.address_space<workgroup>>
    %5 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "scf.for"(%0, %1, %3) ({
    ^bb0(%arg1: index):
      %6 = "arith.constant"() <{value = 96 : index}> : () -> index
      %7 = "arith.cmpi"(%arg1, %6) <{predicate = 2 : i64}> : (index, index) -> i1
      %8 = "arith.constant"() <{value = 2 : index}> : () -> index
      %9 = "arith.select"(%7, %3, %8) : (i1, index, index) -> index
      %10 = "nvgpu.device_async_copy"(%4, %arg1, %arg0, %arg1, %9) <{dstElements = 4 : index, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (memref<?xf32, #gpu.address_space<workgroup>>, index, memref<?xf32>, index, index) -> !nvgpu.device.async.token
      "nvgpu.device_async_wait"(%10) : (!nvgpu.device.async.token) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify device_async_copy_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x128x768xf16>, index, index, index) -> (), sym_name = "fold_nvgpu_device_async_copy_zero_sub_idx"}> ({
  ^bb0(%arg0: memref<2x128x768xf16>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    %2 = "memref.subview"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 3, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 1, 1, 8>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x128x768xf16>, index, index, index) -> memref<1x8xf16, strided<[98304, 1], offset: ?>>
    %3 = "nvgpu.device_async_copy"(%1, %2, %0, %0) <{bypassL1, dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 0, 1, 2, 0>}> : (memref<5x1x64x64xf16, #gpu.address_space<workgroup>>, memref<1x8xf16, strided<[98304, 1], offset: ?>>, index, index) -> !nvgpu.device.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvgpu.device_async_copy' op expected 4 destination indices, got 0"#,
        }
        reject_verify device_async_copy_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x128x768xf16>, index, index, index) -> (), sym_name = "fold_nvgpu_device_async_copy_zero_sub_idx"}> ({
  ^bb0(%arg0: memref<2x128x768xf16>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<5x1x64x64xf16, #gpu.address_space<workgroup>>
    %2 = "memref.subview"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 3, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 1, 1, 8>, static_strides = array<i64: 1, 1, 1>}> : (memref<2x128x768xf16>, index, index, index) -> memref<1x8xf16, strided<[98304, 1], offset: ?>>
    %3 = "nvgpu.device_async_copy"(%1, %0, %0, %0, %0, %2) <{bypassL1, dstElements = 8 : index, operandSegmentSizes = array<i32: 1, 4, 1, 0, 0>}> : (memref<5x1x64x64xf16, #gpu.address_space<workgroup>>, index, index, index, index, memref<1x8xf16, strided<[98304, 1], offset: ?>>) -> !nvgpu.device.async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvgpu.device_async_copy' op expected 2 source indices, got 0"#,
        }
    }
}
