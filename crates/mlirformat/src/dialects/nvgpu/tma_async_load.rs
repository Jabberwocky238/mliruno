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
#[mlir::op("nvgpu.tma.async.load", format = "$tensorMapDescriptor `[` $coordinates `]` `,` $barriers `[` $mbarId `]` `to` $dst (`multicast_mask` `=` $multicastMask^)? (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tensorMapDescriptor) `,` type($barriers) `->` type($dst)", traits(AttrSizedOperandSegments), effects(write(operand = 0)))]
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
    }
}
