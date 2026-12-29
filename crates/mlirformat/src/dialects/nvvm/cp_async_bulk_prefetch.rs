use super::*;

use crate::dialects::llvm::LlvmPtr;

/// Async bulk prefetch from global memory to L2 cache
#[mlir::op(
    "nvvm.cp.async.bulk.prefetch",
    format = "$srcMem `,` $size (`l2_cache_hint` `=` $l2CacheHint^ )? attr-dict `:` type($srcMem)",
    traits(LLVM_PointerInAddressSpace<1>(src_mem), I32(size), I64(l2_cache_hint))
)]
pub struct CpAsyncBulkPrefetchOp {
    #[name = "srcMem"]
    #[dtype(stripped = LlvmPtr)]
    pub src_mem: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
}
