use super::*;

/// Prefetch data to caches.
#[mlir::op(
    "amdgpu.global_prefetch",
    format = "$src `[` $indices `]` $temporalHint $cacheScope (`speculative` $speculative^)? attr-dict `:` qualified(type($src))",
    traits(I64(indices), GlobalPrefetch(src, indices, temporal_hint, cache_scope, speculative), WritesAny, ReadsAny)
)]
pub struct GlobalPrefetchOp {
    pub src: ValueId,
    #[dtype(is = i64)]
    pub indices: Vec<ValueId>,
    #[name = "temporalHint"]
    pub temporal_hint: LoadTemporalHint,
    #[name = "cacheScope"]
    pub cache_scope: CacheScope,
    pub speculative: bool,
}
