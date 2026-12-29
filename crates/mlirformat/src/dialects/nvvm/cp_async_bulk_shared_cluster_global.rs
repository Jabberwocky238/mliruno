use super::*;

use crate::dialects::llvm::LlvmPtr;

/// Async bulk copy from global to Shared {cta or cluster} memory
#[mlir::op(
    "nvvm.cp.async.bulk.shared.cluster.global",
    format = "$dstMem `,` $srcMem `,` $mbar `,` $size (`multicast_mask` `=` $multicastMask^ )? (`l2_cache_hint` `=` $l2CacheHint^ )? attr-dict `:` type($dstMem) `,` type($srcMem)",
    traits(AnyTypeOf<(LLVM_PointerInAddressSpace<3>, LLVM_PointerInAddressSpace<7>)>(dst_mem), LLVM_PointerInAddressSpace<1>(src_mem), LLVM_PointerInAddressSpace<3>(mbar), I32(size), I16(multicast_mask), I64(l2_cache_hint), BulkLoad(dst_mem, multicast_mask))
)]
pub struct CpAsyncBulkGlobalToSharedClusterOp {
    #[name = "dstMem"]
    pub dst_mem: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = LlvmPtr)]
    pub src_mem: ValueId,
    pub mbar: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
    #[name = "multicastMask"]
    #[dtype(is = i16)]
    pub multicast_mask: Option<ValueId>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
}
