#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.prefetch`: Brings the cache line containing an address into the specified cache level
///
/// Prefetches the cache line containing the address given by `addr`. The
/// operand may be a global, local, or generic pointer. When `tensormap` is
/// specified, the operand may instead be a constant or generic pointer. If the
/// address maps to shared memory, the operation has no effect.
///
/// At most one of `cacheLevel` or `tensormap` may be present. The `cacheLevel`
/// attribute selects the target cache level. When combined with `uniform`, the
/// prefetch is performed to the uniform cache, in which case `addr` must be a
/// generic pointer.
///
/// When `tensormap` is used, the line containing `addr` is brought from the
/// constant or parameter state space for later use by `cp.async.bulk.tensor`.
/// If `in_param_space` is specified, the generic pointer is interpreted as
/// referring to the parameter state space.
///
/// `uniform` can be specified after the `cacheLevel` to indicate that the
/// prefetch is performed to the specified uniform cache level. If `uniform` is
/// specified, `addr` must be a generic address pointer and no operation is
/// performed if `addr` maps to a `const`, `local`, or `shared` memory location.
///
/// The `evictPriority` attribute is optional and specifies the cache eviction
/// priority when `cacheLevel` is L2.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-prefetch-prefetchu)
#[mlir::op("nvvm.prefetch", format = "(`level` `=` $cacheLevel^ (`uniform` $uniform^)? `,`)? (`tensormap` $tensormap^ (`in_param_space` $in_param_space^)? `,`)? (`evict_priority` `=` $evictPriority^ `,`)? $addr (`,` `predicate` `=` $predicate^)? attr-dict `:` type($addr, $predicate)", ods("cacheLevel" = C::Dialect("nvvm.prefetch_cache_level"), "evictPriority" = C::Dialect("nvvm.cache_eviction_priority"), "tensormap" = C::Unit, "uniform" = C::Unit, "in_param_space" = C::Unit))]
pub struct PrefetchOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[attr(name = "cacheLevel", dialect = "nvvm<prefetch_cache_level")]
    pub cache_level: Option<Attribute<'a>>,
    #[attr(name = "evictPriority", dialect = "nvvm<cache_eviction_priority")]
    pub evict_priority: Option<Attribute<'a>>,
    pub tensormap: bool,
    pub uniform: bool,
    pub in_param_space: bool,
    pub addr_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}
