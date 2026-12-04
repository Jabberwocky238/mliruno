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
#[mlir::op("amdgpu.fat_raw_buffer_cast", format = "$source oilist (`validBytes` `(` $validBytes `)` | `cacheSwizzleStride` `(` $cacheSwizzleStride `)` | `boundsCheck` `(` $boundsCheck `)` | `resetOffset` $resetOffset ) attr-dict `:` type($source) `to` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable), effects(), ods("boundsCheck" = C::Bool, "resetOffset" = C::Unit), kinds(results = [K::MemRef]))]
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
