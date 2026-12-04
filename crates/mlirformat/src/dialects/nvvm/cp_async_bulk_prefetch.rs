#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cp.async.bulk.prefetch`: Async bulk prefetch from global memory to L2 cache
///
/// Initiates an asynchronous prefetch of data from the location
/// specified by `srcMem` to the L2 cache.
///
/// The `l2CacheHint` operand is optional, and it is used to specify cache
/// eviction policy that may be used during the memory access.
///
/// Example:
/// ```mlir
///   nvvm.cp.async.bulk.prefetch %src, %size : !llvm.ptr<1>
///
///   // with l2_cache_hint
///   nvvm.cp.async.bulk.prefetch %src, %size l2_cache_hint = %ch : !llvm.ptr<1>
/// ```
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk-prefetch)
#[mlir::op("nvvm.cp.async.bulk.prefetch", format = "$srcMem `,` $size (`l2_cache_hint` `=` $l2CacheHint^)? attr-dict `:` type($srcMem)")]
pub struct CpAsyncBulkPrefetchOp<'a> {
    #[slot(src_mem_ty, name = "srcMem")]
    pub src_mem: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub src_mem_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
}
