use super::*;

/// Brings the cache line containing an address into the specified cache level
#[mlir::op(
    "nvvm.prefetch",
    format = "(`level` `=` $cacheLevel^ (`uniform` $uniform^)? `,`)? (`tensormap` $tensormap^ (`in_param_space` $in_param_space^)? `,`)? (`evict_priority` `=` $evictPriority^ `,`)? $addr (`,` `predicate` `=` $predicate^)? attr-dict `:` type(operands)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<1>, LLVM_PointerInAddressSpace<5>, LLVM_PointerInAddressSpace<0>, LLVM_PointerInAddressSpace<4>)>(addr), I1(predicate), Prefetch(cache_level, evict_priority, addr, predicate, tensormap, uniform, in_param_space))
)]
pub struct PrefetchOp {
    #[name = "cacheLevel"]
    #[attr(dialect = "nvvm<prefetch_cache_level")]
    pub cache_level: Option<Attribute<'static>>,
    #[name = "evictPriority"]
    #[attr(dialect = "nvvm<cache_eviction_priority")]
    pub evict_priority: Option<Attribute<'static>>,
    pub addr: ValueId,
    pub predicate: Option<ValueId>,
    pub tensormap: bool,
    pub uniform: bool,
    pub in_param_space: bool,
}
