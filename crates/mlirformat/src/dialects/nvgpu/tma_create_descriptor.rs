#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.create.descriptor`: TMA create descriptor
///
/// The Op creates a tensor map descriptor object representing tiled memory
/// region. To do that it calls CUDA Driver's `cuTensorMapEncodeTiled`. The
/// descriptor is used by Tensor Memory Access (TMA).
///
/// The `tensor` is the source tensor to be tiled.
///
/// The `boxDimensions` is the size of the tiled memory region in each dimension.
///
/// For more information see below:
/// https://docs.nvidia.com/cuda/cuda-driver-api/group__CUDA__TENSOR__MEMORY.html
#[mlir::op(
    "nvgpu.tma.create.descriptor",
    format = "$tensor `box` `[` $boxDimensions `]` attr-dict `:` type($tensor) `->` type($tensorMap)",
    results(tensor_map),
    types(
        "tensor" = Tp::And(&[
            Tp::UnrankedMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "boxDimensions" = Tp::Index,
        "tensorMap" = Tp::Dialect("nvgpu.tensormap.descriptor")
    )
)]
pub struct TmaCreateDescriptorOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(box_dimensions_ty, name = "boxDimensions")]
    pub box_dimensions: Vec<ValueId>,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub box_dimensions_ty: Type<'a>,
    #[dtype(name = "tensorMap", strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tma_create_descriptor_upstream {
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
func.func @create_tensor_map(%devicePtr2d : memref<64x128xf32>, %devicePtr1d : memref<128xf32>) {
  %crd0 = arith.constant 64 : index
  %crd1 = arith.constant 128 : index
  %devicePtr2d_unranked = memref.cast %devicePtr2d : memref<64x128xf32> to memref<*xf32>
  %tensorMap2d = nvgpu.tma.create.descriptor %devicePtr2d_unranked box[%crd0, %crd1] : memref<*xf32> -> !tensorMap2d

  %devicePtr1d_unranked = memref.cast %devicePtr1d : memref<128xf32> to memref<*xf32>
  %tensorMap1d = nvgpu.tma.create.descriptor %devicePtr1d_unranked box[%crd1] : memref<*xf32> -> !tensorMap1d
  func.return
}
"#,
            custom: r#"module {
  func.func @create_tensor_map(%arg0: memref<64x128xf32>, %arg1: memref<128xf32>) {
    %c64 = arith.constant 64 : index
    %c128 = arith.constant 128 : index
    %cast = memref.cast %arg0 : memref<64x128xf32> to memref<*xf32>
    %0 = nvgpu.tma.create.descriptor %cast box[%c64, %c128] : memref<*xf32> -> <tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>
    %cast_0 = memref.cast %arg1 : memref<128xf32> to memref<*xf32>
    %1 = nvgpu.tma.create.descriptor %cast_0 box[%c128] : memref<*xf32> -> <tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf32>, memref<128xf32>) -> (), sym_name = "create_tensor_map"}> ({
  ^bb0(%arg0: memref<64x128xf32>, %arg1: memref<128xf32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "arith.constant"() <{value = 128 : index}> : () -> index
    %2 = "memref.cast"(%arg0) : (memref<64x128xf32>) -> memref<*xf32>
    %3 = "nvgpu.tma.create.descriptor"(%2, %0, %1) : (memref<*xf32>, index, index) -> !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>
    %4 = "memref.cast"(%arg1) : (memref<128xf32>) -> memref<*xf32>
    %5 = "nvgpu.tma.create.descriptor"(%4, %1) : (memref<*xf32>, index) -> !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tma_create_descriptor_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf32>, memref<128xf32>) -> (), sym_name = "create_tensor_map"}> ({
  ^bb0(%arg0: memref<64x128xf32>, %arg1: memref<128xf32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "arith.constant"() <{value = 128 : index}> : () -> index
    %2 = "memref.cast"(%arg0) : (memref<64x128xf32>) -> memref<*xf32>
    %3 = "nvgpu.tma.create.descriptor"(%2) : (memref<*xf32>) -> !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>
    %4 = "memref.cast"(%arg1) : (memref<128xf32>) -> memref<*xf32>
    %5 = "nvgpu.tma.create.descriptor"(%4, %1) : (memref<*xf32>, index) -> !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @create_tensor_map(%arg0: memref<64x128xf32>, %arg1: memref<128xf32>) {
    %c64 = arith.constant 64 : index
    %c128 = arith.constant 128 : index
    %cast = memref.cast %arg0 : memref<64x128xf32> to memref<*xf32>
    %0 = nvgpu.tma.create.descriptor %cast box[] : memref<*xf32> -> <tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>
    %cast_0 = memref.cast %arg1 : memref<128xf32> to memref<*xf32>
    %1 = nvgpu.tma.create.descriptor %cast_0 box[%c128] : memref<*xf32> -> <tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64x128xf32>, memref<128xf32>) -> (), sym_name = "create_tensor_map"}> ({
  ^bb0(%arg0: memref<64x128xf32>, %arg1: memref<128xf32>):
    %0 = "arith.constant"() <{value = 64 : index}> : () -> index
    %1 = "arith.constant"() <{value = 128 : index}> : () -> index
    %2 = "memref.cast"(%arg0) : (memref<64x128xf32>) -> memref<*xf32>
    %3 = "nvgpu.tma.create.descriptor"(%2) : (memref<*xf32>) -> !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>
    %4 = "memref.cast"(%arg1) : (memref<128xf32>) -> memref<*xf32>
    %5 = "nvgpu.tma.create.descriptor"(%4, %1) : (memref<*xf32>, index) -> !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
