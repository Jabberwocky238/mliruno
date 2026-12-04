#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.fat_raw_buffer_cast`: Create a raw buffer fat pointer that matches `memref`
///
/// Wraps the memory pointed to by `source` as a raw buffer fat pointer, or,
/// in LLVM terms, a `ptr addrspace(7)`, returning a memref that has the same
/// sizes and layout but the `#amdgpu.address_space<fat_raw_buffer>`
/// address space.
///
/// This memref can be used with standard memref operations like `memref.load`,
/// `memref.store`, and `memref.atomicrmw`, which will be lowered to the relevant
/// buffer intrinsics. (`vector.masked_load/store` will work once there's backend
/// support for lowering them, and then this document will be updated)
///
/// If `validBytes` is given, it is the number of bytes that will be valid as
/// an offset to `out`. If it is not provided, this will be inferred from
/// the size of the memref during lowering. This size is
/// max_{d = 0 upto rank(source)} (sizes[d] * strides[d]) * sizeof(element type).
///
/// The flags of the buffer descriptor will be set up to enable raw usage -
/// for example, stride = 0, add_tid = 0, and so on. The `boundsCheck`
/// property determines if bounds checking is enabled or not (on architectures
/// where this can be controlled - that is, on RDNA chips).
///
/// If `cacheSwizzleStride` is provided, L1 cache swizzling will be enabled
/// on architectures that support it. This swizzling, unlike the main swizzling
/// mode (whose usage makes a buffer non-raw) does not affect index calculation,
/// but does affect cache behavior. Mixing access between cache-swizzled raw
/// buffers and other forms of memory access, like ordinary pointer loads or
/// unswizzled buffer pointers can cause incorrect behavior and must be avoided.
///
/// This operation preserves the sizes, strides, and offset of the input
/// memref - they'll be added in by `memref.load` later. However, if
/// `resetOffset` is set, that offset will be added to the base pointer.
/// If the value of the memref's offset is not uniform (independent of the lane/thread ID),
/// this will lead to substantially decreased performance due to the need for
/// a waterfall loop on the base address of the buffer resource.
#[mlir::op(
    "amdgpu.fat_raw_buffer_cast",
    format = "$source oilist (`validBytes` `(` $validBytes `)` | `cacheSwizzleStride` `(` $cacheSwizzleStride `)` | `boundsCheck` `(` $boundsCheck `)` | `resetOffset` $resetOffset) attr-dict `:` type($source) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "boundsCheck" = C::Bool,
        "resetOffset" = C::Unit
    ),
    kinds(results = [K::MemRef]),
    types(
        "source" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "validBytes" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "cacheSwizzleStride" = Tp::Int(
            Some(14),
            Some(Sign::Signless)
        ),
        "result" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct FatRawBufferCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(valid_bytes_ty, name = "validBytes")]
    pub valid_bytes: Vec<ValueId>,
    #[slot(cache_swizzle_stride_ty, name = "cacheSwizzleStride")]
    pub cache_swizzle_stride: Vec<ValueId>,
    #[attr(name = "boundsCheck", default = "true")]
    pub bounds_check: Option<Attribute<'a>>,
    #[attr(name = "resetOffset")]
    pub reset_offset: bool,
    pub source_ty: Type<'a>,
    #[dtype(is = i64)]
    pub valid_bytes_ty: Type<'a>,
    #[dtype(is = i14)]
    pub cache_swizzle_stride_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fat_raw_buffer_cast_accept_0 {
            input: r#"func.func @fat_raw_buffer_cast_static_dim(%arg0: memref<2x3xf32>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %cast = amdgpu.fat_raw_buffer_cast %arg0 : memref<2x3xf32>
      to memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>
  %d0 = memref.dim %cast, %c0 : memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>
  %d1 = memref.dim %cast, %c1 : memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>
  return %d0, %d1 : index, index
}
"#,
            custom: r#"module {
  func.func @fat_raw_buffer_cast_static_dim(%arg0: memref<2x3xf32>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = amdgpu.fat_raw_buffer_cast %arg0 : memref<2x3xf32> to memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>
    %dim = memref.dim %0, %c0 : memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>
    %dim_0 = memref.dim %0, %c1 : memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>
    return %dim, %dim_0 : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x3xf32>) -> (index, index), sym_name = "fat_raw_buffer_cast_static_dim"}> ({
  ^bb0(%arg0: memref<2x3xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "amdgpu.fat_raw_buffer_cast"(%arg0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<2x3xf32>) -> memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>
    %3 = "memref.dim"(%2, %0) : (memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>, index) -> index
    %4 = "memref.dim"(%2, %1) : (memref<2x3xf32, #amdgpu.address_space<fat_raw_buffer>>, index) -> index
    "func.return"(%3, %4) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fat_raw_buffer_cast_accept_1 {
            input: r#"func.func @fat_raw_buffer_cast_dynamic_dim(%arg0: memref<4x?xf32>) -> (index, index) {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %cast = amdgpu.fat_raw_buffer_cast %arg0 : memref<4x?xf32>
      to memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>
  %d0 = memref.dim %cast, %c0 : memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>
  %d1 = memref.dim %cast, %c1 : memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>
  return %d0, %d1 : index, index
}
"#,
            custom: r#"module {
  func.func @fat_raw_buffer_cast_dynamic_dim(%arg0: memref<4x?xf32>) -> (index, index) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = amdgpu.fat_raw_buffer_cast %arg0 : memref<4x?xf32> to memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>
    %dim = memref.dim %0, %c0 : memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>
    %dim_0 = memref.dim %0, %c1 : memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>
    return %dim, %dim_0 : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x?xf32>) -> (index, index), sym_name = "fat_raw_buffer_cast_dynamic_dim"}> ({
  ^bb0(%arg0: memref<4x?xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "amdgpu.fat_raw_buffer_cast"(%arg0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>}> : (memref<4x?xf32>) -> memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>
    %3 = "memref.dim"(%2, %0) : (memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>, index) -> index
    %4 = "memref.dim"(%2, %1) : (memref<4x?xf32, #amdgpu.address_space<fat_raw_buffer>>, index) -> index
    "func.return"(%3, %4) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fat_raw_buffer_cast_accept_2 {
            input: r#"!tSrc = memref<?x?xi32, strided<[?, ?], offset: ?>>
!tDst = memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>
!tRes = memref<i32, #amdgpu.address_space<fat_raw_buffer>>
func.func @resolve_metadata_no_base_ptr(%arg0: !tSrc) -> (!tDst, index, index, index, index, index) {
  %cast = amdgpu.fat_raw_buffer_cast %arg0 resetOffset : !tSrc to !tDst
  %base, %offset, %size:2, %stride:2 = memref.extract_strided_metadata %cast : !tDst -> !tRes, index, index, index, index, index
  func.return %cast, %offset, %size#0, %size#1, %stride#0, %stride#1 : !tDst, index, index, index, index, index
}
"#,
            custom: r#"module {
  func.func @resolve_metadata_no_base_ptr(%arg0: memref<?x?xi32, strided<[?, ?], offset: ?>>) -> (memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>, index, index, index, index, index) {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 resetOffset : memref<?x?xi32, strided<[?, ?], offset: ?>> to memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>
    %base_buffer, %offset, %sizes:2, %strides:2 = memref.extract_strided_metadata %0 : memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>> -> memref<i32, #amdgpu.address_space<fat_raw_buffer>>, index, index, index, index, index
    return %0, %offset, %sizes#0, %sizes#1, %strides#0, %strides#1 : memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>, index, index, index, index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi32, strided<[?, ?], offset: ?>>) -> (memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>, index, index, index, index, index), sym_name = "resolve_metadata_no_base_ptr"}> ({
  ^bb0(%arg0: memref<?x?xi32, strided<[?, ?], offset: ?>>):
    %0 = "amdgpu.fat_raw_buffer_cast"(%arg0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 0, 0>, resetOffset}> : (memref<?x?xi32, strided<[?, ?], offset: ?>>) -> memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>
    %1:6 = "memref.extract_strided_metadata"(%0) : (memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>) -> (memref<i32, #amdgpu.address_space<fat_raw_buffer>>, index, index, index, index, index)
    "func.return"(%0, %1#1, %1#2, %1#3, %1#4, %1#5) : (memref<?x?xi32, strided<[?, ?]>, #amdgpu.address_space<fat_raw_buffer>>, index, index, index, index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fat_raw_buffer_cast_cover_0 {
            input: r#"func.func @fat_raw_buffer_cast_valid_bytes(%buf: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
  %cu64_max = arith.constant -1 : i64
  %ret = amdgpu.fat_raw_buffer_cast %buf validBytes(%cu64_max) : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  return %ret : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
}
"#,
            custom: r#"module {
  func.func @fat_raw_buffer_cast_valid_bytes(%arg0: memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
    %c-1_i64 = arith.constant -1 : i64
    %0 = amdgpu.fat_raw_buffer_cast %arg0 validBytes(%c-1_i64) : memref<8xi32, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast_valid_bytes"}> ({
  ^bb0(%arg0: memref<8xi32, #gpu.address_space<global>>):
    %0 = "arith.constant"() <{value = -1 : i64}> : () -> i64
    %1 = "amdgpu.fat_raw_buffer_cast"(%arg0, %0) <{boundsCheck = true, operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<8xi32, #gpu.address_space<global>>, i64) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%1) : (memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fat_raw_buffer_cast_cover_1 {
            input: r#"func.func @fat_raw_buffer_cast(%m: memref<8xi32, strided<[1], offset: ?>>, %validBytes: i64, %cacheSwizzle: i14) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
  %ret = amdgpu.fat_raw_buffer_cast %m validBytes(%validBytes) cacheSwizzleStride(%cacheSwizzle) boundsCheck(false) resetOffset
    : memref<8xi32, strided<[1], offset: ?>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  func.return %ret : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
}
"#,
            custom: r#"module {
  func.func @fat_raw_buffer_cast(%arg0: memref<8xi32, strided<[1], offset: ?>>, %arg1: i64, %arg2: i14) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
    %0 = amdgpu.fat_raw_buffer_cast %arg0 validBytes(%arg1) cacheSwizzleStride(%arg2) boundsCheck(false) resetOffset : memref<8xi32, strided<[1], offset: ?>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    return %0 : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8xi32, strided<[1], offset: ?>>, i64, i14) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>, sym_name = "fat_raw_buffer_cast"}> ({
  ^bb0(%arg0: memref<8xi32, strided<[1], offset: ?>>, %arg1: i64, %arg2: i14):
    %0 = "amdgpu.fat_raw_buffer_cast"(%arg0, %arg1, %arg2) <{boundsCheck = false, operandSegmentSizes = array<i32: 1, 1, 1>, resetOffset}> : (memref<8xi32, strided<[1], offset: ?>>, i64, i14) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
    "func.return"(%0) : (memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
