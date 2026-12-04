#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cp.async.bulk.global.shared.cta`: Async bulk copy from Shared CTA memory to Global memory
///
/// Initiates an asynchronous copy operation from Shared CTA memory to
/// global memory. The 32-bit operand `size` specifies the amount of
/// memory to be copied, in terms of number of bytes. `size` must be a
/// multiple of 16. The `l2CacheHint` operand is optional, and it is used
/// to specify cache eviction policy that may be used during the memory
/// access. The `byteMask` operand is optional. The i-th bit in the 16-bit
/// wide `byteMask` specifies whether the i-th byte of each 16-byte wide
/// chunk of source data is copied to the destination. If the bit is set,
/// the byte is copied.
///
/// Example:
/// ```mlir
///   nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size
///       : !llvm.ptr<1>, !llvm.ptr<3>
///
///   // with l2_cache_hint
///   nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size l2_cache_hint = %ch
///       : !llvm.ptr<1>, !llvm.ptr<3>
///
///   // with byte_mask
///   nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size byte_mask = %mask
///       : !llvm.ptr<1>, !llvm.ptr<3>
///
///   // with both l2_cache_hint and byte_mask
///   nvvm.cp.async.bulk.global.shared.cta %dst, %src, %size l2_cache_hint = %ch byte_mask = %mask
///       : !llvm.ptr<1>, !llvm.ptr<3>
/// ```
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk)
#[mlir::op("nvvm.cp.async.bulk.global.shared.cta", format = "$dstMem `,` $srcMem `,` $size (`l2_cache_hint` `=` $l2CacheHint^)? (`byte_mask` `=` $byteMask^)? attr-dict `:` type($dstMem) `,` type($srcMem)", traits(AttrSizedOperandSegments))]
pub struct CpAsyncBulkSharedCTAToGlobalOp<'a> {
    #[slot(dst_mem_ty, name = "dstMem")]
    pub dst_mem: ValueId,
    #[slot(src_mem_ty, name = "srcMem")]
    pub src_mem: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    #[slot(byte_mask_ty, name = "byteMask")]
    pub byte_mask: Vec<ValueId>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub dst_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub src_mem_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
    #[dtype(is = i16)]
    pub byte_mask_ty: Type<'a>,
}
