use super::*;

use crate::dialects::llvm::LlvmPtr;

/// Async bulk copy from Shared CTA memory to Shared cluster memory
#[mlir::op(
    "nvvm.cp.async.bulk.shared.cluster.shared.cta",
    format = "$dstMem `,` $srcMem `,` $mbar `,` $size attr-dict `:` type($dstMem) `,` type($srcMem)",
    traits(LLVM_PointerInAddressSpace<7>(dst_mem), LLVM_PointerInAddressSpace<3>(src_mem, mbar), I32(size))
)]
pub struct CpAsyncBulkSharedCTAToSharedClusterOp {
    #[name = "dstMem"]
    #[dtype(stripped = LlvmPtr)]
    pub dst_mem: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = LlvmPtr)]
    pub src_mem: ValueId,
    pub mbar: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
}
