use super::*;

/// Create a raw buffer fat pointer that matches `memref`
#[mlir::op(
    "amdgpu.fat_raw_buffer_cast",
    format = "$source oilist (`validBytes` `(` $validBytes `)` | `cacheSwizzleStride` `(` $cacheSwizzleStride `)` | `boundsCheck` `(` $boundsCheck `)` | `resetOffset` $resetOffset ) attr-dict `:` type($source) `to` type($result)",
    traits(BoolAttr(bounds_check), I64(valid_bytes), I<14>(cache_swizzle_stride), AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, FatRawBufferCast(source, reset_offset, result))
)]
pub struct FatRawBufferCastOp {
    pub source: ValueId,
    #[name = "validBytes"]
    #[dtype(is = i64)]
    pub valid_bytes: Option<ValueId>,
    #[name = "cacheSwizzleStride"]
    #[dtype(is = i14)]
    pub cache_swizzle_stride: Option<ValueId>,
    #[name = "boundsCheck"]
    #[attr(default = "true")]
    pub bounds_check: Option<Attribute<'static>>,
    #[name = "resetOffset"]
    pub reset_offset: bool,
    pub result: Type<'static>,
}
