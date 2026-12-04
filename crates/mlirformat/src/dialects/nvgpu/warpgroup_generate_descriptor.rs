#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.warpgroup.generate.descriptor`: Generate a warpgroup matrix descriptor
///
/// This Op builds a `nvgpu.warpgroup.descriptor` that is used by
/// `nvgpu.warpgroup.mma` to perform warpgroup-level matrix multiply and
/// accumulate.
///
/// The descriptor specifies the properties of the matrix in shared memory that
/// is a multiplicand in the matrix multiply and accumulate operation.
#[mlir::op(
    "nvgpu.warpgroup.generate.descriptor",
    format = "$tensor `,` $tensorMap attr-dict `:` type($tensor) `,` type($tensorMap) `->` type($descriptor)",
    results(descriptor),
    effects(read(operand = 0)),
    kinds(operands = [
        K::MemRef,
        K::Any
    ]),
    types(
        "tensor" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "tensorMap" = Tp::Dialect("nvgpu.tensormap.descriptor"),
        "descriptor" = Tp::Dialect("nvgpu.warpgroup.descriptor")
    )
)]
pub struct WarpgroupGenerateDescriptorOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(tensor_map_ty, name = "tensorMap")]
    pub tensor_map: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_ty: Type<'a>,
    #[dtype(strip = "nvgpu.warpgroup.descriptor")]
    pub descriptor: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept warpgroup_generate_descriptor_upstream {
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
memref.global "private" @dynamicShmem : memref<0xf16,3>
func.func @create_wgmma_descriptor(%tensorMap : !tensorMap) -> !nvgpu.warpgroup.descriptor<tensor=memref<128x64xf16,3>>{
  %dynamicMem = memref.get_global @dynamicShmem : memref<0xf16, 3>
  %lhsShmem = memref.reinterpret_cast %dynamicMem to offset: [0], sizes: [128,64], strides: [64,1] : memref<0xf16, 3> to memref<128x64xf16,3>
  %descA = nvgpu.warpgroup.generate.descriptor %lhsShmem, %tensorMap : memref<128x64xf16,3>, !tensorMap -> !nvgpu.warpgroup.descriptor<tensor=memref<128x64xf16,3>>
  func.return %descA : !nvgpu.warpgroup.descriptor<tensor=memref<128x64xf16,3>>
}
"#,
            custom: r#"module {
  memref.global "private" @dynamicShmem : memref<0xf16, 3>
  func.func @create_wgmma_descriptor(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>> {
    %0 = memref.get_global @dynamicShmem : memref<0xf16, 3>
    %reinterpret_cast = memref.reinterpret_cast %0 to offset: [0], sizes: [128, 64], strides: [64, 1] : memref<0xf16, 3> to memref<128x64xf16, 3>
    %1 = nvgpu.warpgroup.generate.descriptor %reinterpret_cast, %arg0 : memref<128x64xf16, 3>, <tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none> -> <tensor = memref<128x64xf16, 3>>
    return %1 : !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "memref.global"() <{sym_name = "dynamicShmem", sym_visibility = "private", type = memref<0xf16, 3>}> : () -> ()
  "func.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>, sym_name = "create_wgmma_descriptor"}> ({
  ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>):
    %0 = "memref.get_global"() <{name = @dynamicShmem}> : () -> memref<0xf16, 3>
    %1 = "memref.reinterpret_cast"(%0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64: 0>, static_sizes = array<i64: 128, 64>, static_strides = array<i64: 64, 1>}> : (memref<0xf16, 3>) -> memref<128x64xf16, 3>
    %2 = "nvgpu.warpgroup.generate.descriptor"(%1, %arg0) : (memref<128x64xf16, 3>, !nvgpu.tensormap.descriptor<tensor = memref<128x64xf16, 3>, swizzle = swizzle_128b, l2promo = none, oob = zero, interleave = none>) -> !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
    "func.return"(%2) : (!nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
