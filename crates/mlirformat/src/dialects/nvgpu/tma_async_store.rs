#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvgpu.tma.async.store`: TMA asynchronous store
///
/// The Op store a tile memory region from global memory to shared memory by
/// Tensor Memory Access (TMA).
///
/// `$tensorMapDescriptor` is tensor map descriptor which has information about
/// tile shape. The descriptor is created by `nvgpu.tma.create.descriptor`
#[mlir::op(
    "nvgpu.tma.async.store",
    verifier,
    format = "$src `to` $tensorMapDescriptor `[` $coordinates `]` (`,` `predicate` `=` $predicate^)? attr-dict `:` type($src) `->` type($tensorMapDescriptor)",
    traits(AttrSizedOperandSegments),
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    types(
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "tensorMapDescriptor" = Tp::Dialect("nvgpu.tensormap.descriptor"),
        "coordinates" = Tp::Index,
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct TmaAsyncStoreOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(tensor_map_descriptor_ty, name = "tensorMapDescriptor")]
    pub tensor_map_descriptor: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    pub src_ty: Type<'a>,
    #[dtype(strip = "nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor_ty: Type<'a>,
    #[dtype(is = index)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for TmaAsyncStoreOp<'a> {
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
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tma_async_store_accept_0 {
            input: r#"gpu.module @main_kernel {

  gpu.func @main_kernel(%arg0: !nvgpu.tensormap.descriptor<
        tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, 
        oob = zero, interleave = none>) kernel attributes 
        { gpu.known_block_size = array<i32: 128, 1, 1>, 
          gpu.known_grid_size = array<i32: 1, 1, 1>
        } 
  {
    %c0 = arith.constant 0 : index
    %0 = gpu.thread_id x
    %1 = arith.cmpi eq, %0, %c0 : index
    %2 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
    %view = memref.view %2[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x32xf32, #gpu.address_space<workgroup>>
    nvgpu.tma.async.store %view to %arg0[%c0, %c0], predicate = %1 : memref<128x32xf32, #gpu.address_space<workgroup>> -> <tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
    nvvm.cp.async.bulk.commit.group
    nvvm.cp.async.bulk.wait_group 0
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @main_kernel {
    gpu.func @main_kernel(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>) kernel attributes {gpu.known_block_size = array<i32: 128, 1, 1>, gpu.known_grid_size = array<i32: 1, 1, 1>} {
      %c0 = arith.constant 0 : index
      %thread_id_x = gpu.thread_id x
      %0 = arith.cmpi eq, %thread_id_x, %c0 : index
      %1 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %1[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<128x32xf32, #gpu.address_space<workgroup>>
      nvgpu.tma.async.store %view to %arg0[%c0, %c0], predicate = %0 : memref<128x32xf32, #gpu.address_space<workgroup>> -> <tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
      nvvm.cp.async.bulk.commit.group
      nvvm.cp.async.bulk.wait_group 0
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "main_kernel"}> ({
    "gpu.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>) -> (), kernel}> ({
    ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %2 = "arith.cmpi"(%1, %0) <{predicate = 0 : i64}> : (index, index) -> i1
      %3 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %4 = "memref.view"(%3, %0) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x32xf32, #gpu.address_space<workgroup>>
      "nvgpu.tma.async.store"(%4, %arg0, %0, %0, %2) <{operandSegmentSizes = array<i32: 1, 1, 2, 1>}> : (memref<128x32xf32, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, index, index, i1) -> ()
      "nvvm.cp.async.bulk.commit.group"() : () -> ()
      "nvvm.cp.async.bulk.wait_group"() <{group = 0 : i32}> : () -> ()
      "gpu.return"() : () -> ()
    }) {gpu.known_block_size = array<i32: 128, 1, 1>, gpu.known_grid_size = array<i32: 1, 1, 1>, sym_name = "main_kernel"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tma_async_store_cover_0 {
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
func.func @async_tma_store(%tensorMap1d: !tensorMap1d, %tensorMap2d: !tensorMap2d, %tensorMap3d: !tensorMap3d, %tensorMap4d: !tensorMap4d, %tensorMap5d: !tensorMap5d,
                           %buffer1d: memref<128xf32,3>,
                           %buffer2d: memref<32x8xf32,3>,
                           %buffer3d: memref<2x32x16xf32,3>,
                           %buffer4d: memref<2x2x32x32xf32,3>,
                           %buffer5d: memref<2x2x2x32x32xf32,3>) {
  %c0 = arith.constant 0 : index
  %crd0 = arith.constant 0 : index
  %crd1 = arith.constant 0 : index
  nvgpu.tma.async.store %buffer1d to %tensorMap1d[%crd0] : memref<128xf32,3> -> !tensorMap1d
  nvgpu.tma.async.store %buffer2d to %tensorMap2d[%crd0, %crd1]  : memref<32x8xf32,3> -> !tensorMap2d
  nvgpu.tma.async.store %buffer3d to %tensorMap3d[%crd0, %crd1, %crd0]  : memref<2x32x16xf32,3> -> !tensorMap3d
  nvgpu.tma.async.store %buffer4d to %tensorMap4d[%crd0, %crd1, %crd1, %crd0]  : memref<2x2x32x32xf32,3> -> !tensorMap4d
  nvgpu.tma.async.store %buffer5d to %tensorMap5d[%crd0, %crd1, %crd1, %crd0, %crd0]  : memref<2x2x2x32x32xf32,3> -> !tensorMap5d
  func.return
}
"#,
            custom: r#"module {
  func.func @async_tma_store(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, %arg2: !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, %arg3: !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, %arg4: !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, %arg5: memref<128xf32, 3>, %arg6: memref<32x8xf32, 3>, %arg7: memref<2x32x16xf32, 3>, %arg8: memref<2x2x32x32xf32, 3>, %arg9: memref<2x2x2x32x32xf32, 3>) {
    %c0 = arith.constant 0 : index
    %c0_0 = arith.constant 0 : index
    %c0_1 = arith.constant 0 : index
    nvgpu.tma.async.store %arg5 to %arg0[%c0_0] : memref<128xf32, 3> -> <tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>
    nvgpu.tma.async.store %arg6 to %arg1[%c0_0, %c0_1] : memref<32x8xf32, 3> -> <tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>
    nvgpu.tma.async.store %arg7 to %arg2[%c0_0, %c0_1, %c0_0] : memref<2x32x16xf32, 3> -> <tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>
    nvgpu.tma.async.store %arg8 to %arg3[%c0_0, %c0_1, %c0_1, %c0_0] : memref<2x2x32x32xf32, 3> -> <tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>
    nvgpu.tma.async.store %arg9 to %arg4[%c0_0, %c0_1, %c0_1, %c0_0, %c0_0] : memref<2x2x2x32x32xf32, 3> -> <tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, memref<128xf32, 3>, memref<32x8xf32, 3>, memref<2x32x16xf32, 3>, memref<2x2x32x32xf32, 3>, memref<2x2x2x32x32xf32, 3>) -> (), sym_name = "async_tma_store"}> ({
  ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, %arg1: !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, %arg2: !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, %arg3: !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, %arg4: !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, %arg5: memref<128xf32, 3>, %arg6: memref<32x8xf32, 3>, %arg7: memref<2x32x16xf32, 3>, %arg8: memref<2x2x32x32xf32, 3>, %arg9: memref<2x2x2x32x32xf32, 3>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    "nvgpu.tma.async.store"(%arg5, %arg0, %1) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> : (memref<128xf32, 3>, !nvgpu.tensormap.descriptor<tensor = memref<128xf32, 3>, swizzle = none, l2promo = none, oob = nan, interleave = none>, index) -> ()
    "nvgpu.tma.async.store"(%arg6, %arg1, %1, %2) <{operandSegmentSizes = array<i32: 1, 1, 2, 0>}> : (memref<32x8xf32, 3>, !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32, 3>, swizzle = swizzle_32b, l2promo = none, oob = zero, interleave = none>, index, index) -> ()
    "nvgpu.tma.async.store"(%arg7, %arg2, %1, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 3, 0>}> : (memref<2x32x16xf32, 3>, !nvgpu.tensormap.descriptor<tensor = memref<2x32x16xf32, 3>, swizzle = swizzle_64b, l2promo = l2promo_64b, oob = zero, interleave = none>, index, index, index) -> ()
    "nvgpu.tma.async.store"(%arg8, %arg3, %1, %2, %2, %1) <{operandSegmentSizes = array<i32: 1, 1, 4, 0>}> : (memref<2x2x32x32xf32, 3>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x32x32xf32, 3>, swizzle = swizzle_128b, l2promo = l2promo_128b, oob = zero, interleave = none>, index, index, index, index) -> ()
    "nvgpu.tma.async.store"(%arg9, %arg4, %1, %2, %2, %1, %1) <{operandSegmentSizes = array<i32: 1, 1, 5, 0>}> : (memref<2x2x2x32x32xf32, 3>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x2x32x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, index, index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify tma_async_store_cover_1 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "main_kernel"}> ({
    "gpu.func"() <{function_type = (!nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>) -> (), kernel}> ({
    ^bb0(%arg0: !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>):
      %0 = "arith.constant"() <{value = 0 : index}> : () -> index
      %1 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %2 = "arith.cmpi"(%1, %0) <{predicate = 0 : i64}> : (index, index) -> i1
      %3 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %4 = "memref.view"(%3, %0) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<128x32xf32, #gpu.address_space<workgroup>>
      "nvgpu.tma.async.store"(%4, %arg0, %2) <{operandSegmentSizes = array<i32: 1, 1, 0, 1>}> : (memref<128x32xf32, #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<128x32xf32, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, i1) -> ()
      "nvvm.cp.async.bulk.commit.group"() : () -> ()
      "nvvm.cp.async.bulk.wait_group"() <{group = 0 : i32}> : () -> ()
      "gpu.return"() : () -> ()
    }) {gpu.known_block_size = array<i32: 128, 1, 1>, gpu.known_grid_size = array<i32: 1, 1, 1>, sym_name = "main_kernel"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"number of coordinates do not match with the rank of tensor descriptor map."#,
        }
    }
}
