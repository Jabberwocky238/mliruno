use super::*;

/// Async bulk copy from Shared CTA memory to Shared cluster memory
#[mlir::op(
    "nvvm.cp.async.bulk.shared.cluster.shared.cta",
    format = "$dstMem `,` $srcMem `,` $mbar `,` $size attr-dict `:` type($dstMem) `,` type($srcMem)"
)]
pub struct CpAsyncBulkSharedCTAToSharedClusterOp {
    #[name = "dstMem"]
    #[dtype(stripped = "!llvm.ptr")]
    pub dst_mem: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = "!llvm.ptr")]
    pub src_mem: ValueId,
    pub mbar: ValueId,
    #[dtype(is = i32)]
    pub size: ValueId,
}
