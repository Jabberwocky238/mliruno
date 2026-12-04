#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.global_prefetch`: Prefetch data to caches.
///
/// Prefetches a cache line to high-level caches using the aligned address of
/// the source `memref` and an offset provided by the indices of the element
/// containing the cache line. This provides temporal hints (e.g., regular
/// or high-priority). Note that out-of-bounds access is allowed in
/// speculative mode. The provided memref must be in the global address space
/// (`#gpu.address_space<global>` or 1).
///
/// This operation was introduced in gfx1250.
///
/// Example:
/// ```mlir
/// amdgpu.global_prefetch %src[%i, %j] RT SE speculative : memref<64x64xf16, #gpu.address_space<global>>
/// ```
#[mlir::op("amdgpu.global_prefetch", format = "$src `[` $indices `]` $temporalHint $cacheScope (`speculative` $speculative^)? attr-dict `:` qualified(type($src))", effects(write(op), read(op)), ods("temporalHint" = C::Dialect("amdgpu.load_temporal_hint"), "cacheScope" = C::Dialect("amdgpu.cache_scope"), "speculative" = C::Unit))]
pub struct GlobalPrefetchOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[attr(name = "temporalHint", dialect = "amdgpu<load_temporal_hint")]
    pub temporal_hint: Attribute<'a>,
    #[attr(name = "cacheScope", dialect = "amdgpu<cache_scope")]
    pub cache_scope: Attribute<'a>,
    pub speculative: bool,
    pub src_ty: Type<'a>,
    #[dtype(is = i64)]
    pub indices_ty: Type<'a>,
}
