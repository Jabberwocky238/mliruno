#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.async.load`: TMA asynchronous load
///
/// The Op loads a tile memory region from global memory to shared memory by
/// Tensor Memory Access (TMA).
///
/// `$tensorMapDescriptor` is tensor map descriptor which has information about
/// tile shape. The descriptor is created by `nvgpu.tma.create.descriptor`
///
/// The Op uses `$barrier` mbarrier based completion mechanism.
#[mlir::op(
    "nvgpu.tma.async.load",
    verifier,
    format = "$tensorMapDescriptor `[` $coordinates `]` `,` $barriers `[` $mbarId `]` `to` $dst (`multicast_mask` `=` $multicastMask^)? (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tensorMapDescriptor) `,` type($barriers) `->` type($dst)",
    traits(AttrSizedOperandSegments),
    effects(write(operand = 0)),
    types(
        "dst" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "barriers" = Tp::Dialect("nvgpu.mbarrier.group"),
        "tensorMapDescriptor" = Tp::Dialect("nvgpu.tensormap.descriptor"),
        "coordinates" = Tp::Index,
        "mbarId" = Tp::Index,
        "multicastMask" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct TmaAsyncLoadOp<'a> {
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(barriers_ty)]
    pub barriers: ValueId,
    #[slot(tensor_map_descriptor_ty, name = "tensorMapDescriptor")]
    pub tensor_map_descriptor: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(mbar_id_ty, name = "mbarId")]
    pub mbar_id: ValueId,
    #[slot(multicast_mask_ty, name = "multicastMask")]
    pub multicast_mask: Vec<ValueId>,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    pub dst_ty: Type<'a>,
    #[dtype(strip = "nvgpu.mbarrier.group")]
    pub barriers_ty: Type<'a>,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor_ty: Type<'a>,
    #[dtype(is = index)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = index)]
    pub mbar_id_ty: Type<'a>,
    #[dtype(is = i16)]
    pub multicast_mask_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for TmaAsyncLoadOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let k = ssa.spec(op).operands.iter().position(|g| g.name == "coordinates");
            if let Some(k) = k {
                let n = ssa.operand_group(op, k).len();
                // the rank of the descriptor's `tensor = memref<..>`
                let rank = ssa.operands(op).iter().find_map(|v| {
                    let text = alloc::string::ToString::to_string(ssa.value_type(*v));
                    let rest = text.split_once("tensor = memref<")?.1;
                    Some(rest.split('x').take_while(|d| d.trim() == "?" || d.trim().parse::<u64>().is_ok()).count())
                });
                if n > 5 {
                    return Err("Maximum 5 coordinates are supported.".into());
                }
                if rank.is_some_and(|r| r != n) {
                    return Err("number of coordinates do not match with the rank of tensor descriptor map.".into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tma_async_load_upstream {
            input: r#"!barrierType = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tokenType = !nvgpu.mbarrier.token
!tensorMap1d = !nvgpu.tensormap.descriptor<tensor = memref<128xf32,3>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!tensorMap2d = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>,       swizzle=swizzle_32b, l2promo = none,        oob = zero, interleave = none>
!tensorMap3d = !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32,3>,     swizzle=swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>
!tensorMap4d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32,3>,   swizzle=swizzle_128b,l2promo = l2promo_128b,oob = zero, interleave = none>
!tensorMap5d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32,3>, swizzle=none,        l2promo = none,        oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tensorMap1dgpuspace = !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!lhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!rhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, strided<[64, 1], offset: 8192>, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!tensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16,3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>
func.func @async_tma_load_gpu_address_space(%tensorMap1d: !tensorMap1dgpuspace,
                          %buffer1d: memref<128xf32, #gpu.address_space<workgroup>>,
                          %mbarrier: !mbarrier) {
  %c0 = arith.constant 0 : index
  %crd0 = arith.constant 0 : index
  %crd1 = arith.constant 0 : index
  nvgpu.tma.async.load %tensorMap1d[%crd0], %mbarrier[%c0] to %buffer1d : !tensorMap1dgpuspace, !mbarrier -> memref<128xf32,#gpu.address_space<workgroup>>
   func.return
}
"#,
            custom: r#"module {
  func.func @async_tma_load_gpu_address_space(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: memref<128xf32, #gpu.address_space<workgroup>>, %arg2: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>) {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %c0_1 = arith.constant 0 : index
    nvgpu.tma.async.load %arg0[%c0_0], %arg2[%c0] to %arg1 : <tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<128xf32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, memref<128xf32, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>) -> (), sym_name = "async_tma_load_gpu_address_space"}> ({
  ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: memref<128xf32, #gpu.address_space<workgroup>>, %arg2: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    "nvgpu.tma.async.load"(%arg1, %arg2, %arg0, %1, %0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 0, 0>}> : (memref<128xf32, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tma_async_load_cover_0 {
            input: r#"!barrierType = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tokenType = !nvgpu.mbarrier.token
!tensorMap1d = !nvgpu.tensormap.descriptor<tensor = memref<128xf32,3>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!tensorMap2d = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>,       swizzle=swizzle_32b, l2promo = none,        oob = zero, interleave = none>
!tensorMap3d = !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32,3>,     swizzle=swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>
!tensorMap4d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32,3>,   swizzle=swizzle_128b,l2promo = l2promo_128b,oob = zero, interleave = none>
!tensorMap5d = !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32,3>, swizzle=none,        l2promo = none,        oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
!tensorMap1dgpuspace = !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>,         swizzle=none,        l2promo = none,        oob = nan,  interleave = none>
!lhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!rhsTensorMap = !nvgpu.tensormap.descriptor<tensor = memref<64x64xf16, strided<[64, 1], offset: 8192>, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>
!tensorMap = !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16,3>, swizzle = swizzle_128b, l2promo=none, oob=zero, interleave=none>
func.func @async_tma_load_multicast(
  %tensorMap1d: !tensorMap1d, %tensorMap2d: !tensorMap2d,
  %tensorMap3d: !tensorMap3d, %tensorMap4d: !tensorMap4d,
  %tensorMap5d: !tensorMap5d, %buffer1d: memref<128xf32,3>,
  %buffer2d: memref<32x8xf32,3>, %buffer3d: memref<2x32x16xf32,3>,
  %buffer4d: memref<2x2x32x32xf32,3>, %buffer5d: memref<2x2x2x32x32xf32,3>,
  %mbarrier: !mbarrier,
  %multicastMask: i16) {
  %c0 = arith.constant 0 : index
  %crd0 = arith.constant 0 : index
  %crd1 = arith.constant 0 : index
  nvgpu.tma.async.load %tensorMap1d[%crd0], %mbarrier[%c0] to %buffer1d multicast_mask = %multicastMask : !tensorMap1d, !mbarrier -> memref<128xf32,3>
  nvgpu.tma.async.load %tensorMap2d[%crd0, %crd1], %mbarrier[%c0] to %buffer2d multicast_mask = %multicastMask : !tensorMap2d, !mbarrier -> memref<32x8xf32,3>
  nvgpu.tma.async.load %tensorMap3d[%crd0, %crd1, %crd0], %mbarrier[%c0] to %buffer3d multicast_mask = %multicastMask : !tensorMap3d, !mbarrier -> memref<2x32x16xf32,3>
  nvgpu.tma.async.load %tensorMap4d[%crd0, %crd1, %crd1, %crd0], %mbarrier[%c0] to %buffer4d multicast_mask = %multicastMask : !tensorMap4d, !mbarrier -> memref<2x2x32x32xf32,3>
  nvgpu.tma.async.load %tensorMap5d[%crd0, %crd1, %crd1, %crd0, %crd0], %mbarrier[%c0] to %buffer5d multicast_mask = %multicastMask : !tensorMap5d, !mbarrier -> memref<2x2x2x32x32xf32,3>
  func.return
}
"#,
            custom: r#"module {
  func.func @async_tma_load_multicast(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, %arg2: !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, %arg3: !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, %arg4: !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, %arg5: memref<128xf32, 3>, %arg6: memref<32x8xf32, 3>, %arg7: memref<2x32x16xf32, 3>, %arg8: memref<2x2x32x32xf32, 3>, %arg9: memref<2x2x2x32x32xf32, 3>, %arg10: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, %arg11: i16) {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %c0_1 = arith.constant 0 : index
    nvgpu.tma.async.load %arg0[%c0_0], %arg10[%c0] to %arg5 multicast_mask = %arg11 : <tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<128xf32, 3>
    nvgpu.tma.async.load %arg1[%c0_0, %c0_1], %arg10[%c0] to %arg6 multicast_mask = %arg11 : <tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<32x8xf32, 3>
    nvgpu.tma.async.load %arg2[%c0_0, %c0_1, %c0_0], %arg10[%c0] to %arg7 multicast_mask = %arg11 : <tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<2x32x16xf32, 3>
    nvgpu.tma.async.load %arg3[%c0_0, %c0_1, %c0_1, %c0_0], %arg10[%c0] to %arg8 multicast_mask = %arg11 : <tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<2x2x32x32xf32, 3>
    nvgpu.tma.async.load %arg4[%c0_0, %c0_1, %c0_1, %c0_0, %c0_0], %arg10[%c0] to %arg9 multicast_mask = %arg11 : <tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<2x2x2x32x32xf32, 3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, memref<128xf32, 3>, memref<32x8xf32, 3>, memref<2x32x16xf32, 3>, memref<2x2x32x32xf32, 3>, memref<2x2x2x32x32xf32, 3>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, i16) -> (), sym_name = "async_tma_load_multicast"}> ({
  ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, %arg2: !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, %arg3: !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, %arg4: !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, %arg5: memref<128xf32, 3>, %arg6: memref<32x8xf32, 3>, %arg7: memref<2x32x16xf32, 3>, %arg8: memref<2x2x32x32xf32, 3>, %arg9: memref<2x2x2x32x32xf32, 3>, %arg10: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, %arg11: i16):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    "nvgpu.tma.async.load"(%arg5, %arg10, %arg0, %1, %0, %arg11) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 0>}> : (memref<128xf32, 3>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, index, index, i16) -> ()
    "nvgpu.tma.async.load"(%arg6, %arg10, %arg1, %1, %2, %0, %arg11) <{operandSegmentSizes = array<i32: 1, 1, 1, 2, 1, 1, 0>}> : (memref<32x8xf32, 3>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, index, index, index, i16) -> ()
    "nvgpu.tma.async.load"(%arg7, %arg10, %arg2, %1, %2, %1, %0, %arg11) <{operandSegmentSizes = array<i32: 1, 1, 1, 3, 1, 1, 0>}> : (memref<2x32x16xf32, 3>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, index, index, index, index, i16) -> ()
    "nvgpu.tma.async.load"(%arg8, %arg10, %arg3, %1, %2, %2, %1, %0, %arg11) <{operandSegmentSizes = array<i32: 1, 1, 1, 4, 1, 1, 0>}> : (memref<2x2x32x32xf32, 3>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, index, index, index, index, index, i16) -> ()
    "nvgpu.tma.async.load"(%arg9, %arg10, %arg4, %1, %2, %2, %1, %1, %0, %arg11) <{operandSegmentSizes = array<i32: 1, 1, 1, 5, 1, 1, 0>}> : (memref<2x2x2x32x32xf32, 3>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, index, index, index, index, index, index, i16) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify tma_async_load_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, memref<128xf32, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>) -> (), sym_name = "async_tma_load_gpu_address_space"}> ({
  ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: memref<128xf32, #gpu.address_space<workgroup>>, %arg2: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    "nvgpu.tma.async.load"(%arg1, %arg2, %arg0, %0) <{operandSegmentSizes = array<i32: 1, 1, 1, 0, 1, 0, 0>}> : (memref<128xf32, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"number of coordinates do not match with the rank of tensor descriptor map."#,
        }
        reject_verify tma_async_load_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, memref<128xf32, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>) -> (), sym_name = "async_tma_load_gpu_address_space"}> ({
  ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: memref<128xf32, #gpu.address_space<workgroup>>, %arg2: !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    "nvgpu.tma.async.load"(%arg1, %arg2, %arg0, %1, %0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 0, 1>}> : (memref<128xf32, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>, index, index, !nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvgpu.tma.async.load' op operand #5 must be 1-bit signless integer, but got '!nvgpu.tensormap.descriptor<tensor = memref<128xf32, #gpu.address_space<workgroup>>, swizzle = none, l2promo = none, oob = nan, interleave = none>'"#,
        }
    }
}
