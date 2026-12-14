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
    #[attr(dialect = "amdgpu<load_temporal_hint")]
    pub temporal_hint: Attribute<'static>,
    #[name = "cacheScope"]
    #[attr(dialect = "amdgpu<cache_scope")]
    pub cache_scope: Attribute<'static>,
    pub speculative: bool,
}
