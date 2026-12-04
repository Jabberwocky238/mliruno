#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cp.async.bulk.shared.cluster.shared.cta`: Async bulk copy from Shared CTA memory to Shared cluster memory
///
/// Initiates an asynchronous copy operation from Shared CTA memory to Shared
/// cluster memory.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk)
#[mlir::op("nvvm.cp.async.bulk.shared.cluster.shared.cta", format = "$dstMem `,` $srcMem `,` $mbar `,` $size attr-dict `:` type($dstMem) `,` type($srcMem)", kinds(operands = [K::Any, K::Any, K::Any, K::Integer]))]
pub struct CpAsyncBulkSharedCTAToSharedClusterOp<'a> {
    #[slot(dst_mem_ty, name = "dstMem")]
    pub dst_mem: ValueId,
    #[slot(src_mem_ty, name = "srcMem")]
    pub src_mem: ValueId,
    #[slot(mbar_ty)]
    pub mbar: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[dtype(is = "!llvm.ptr<7>", strip = "llvm.ptr")]
    pub dst_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub src_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub mbar_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
}
