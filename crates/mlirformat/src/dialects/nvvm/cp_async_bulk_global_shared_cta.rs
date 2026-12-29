use super::*;

use crate::dialects::llvm::LlvmPtr;

/// Async bulk copy from Shared CTA memory to Global memory
#[mlir::op(
    "nvvm.cp.async.bulk.global.shared.cta",
    format = "$dstMem `,` $srcMem `,` $size (`l2_cache_hint` `=` $l2CacheHint^ )? (`byte_mask` `=` $byteMask^ )? attr-dict `:` type($dstMem) `,` type($srcMem)",
    traits(LLVM_PointerInAddressSpace<1>(dst_mem), LLVM_PointerInAddressSpace<3>(src_mem), I32(size), I64(l2_cache_hint), I16(byte_mask))
)]
pub struct CpAsyncBulkSharedCTAToGlobalOp {
    #[name = "dstMem"]
    #[dtype(stripped = LlvmPtr)]
    pub dst_mem: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = LlvmPtr)]
    pub src_mem: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
    #[name = "byteMask"]
    #[dtype(is = i16)]
    pub byte_mask: Option<ValueId>,
}
