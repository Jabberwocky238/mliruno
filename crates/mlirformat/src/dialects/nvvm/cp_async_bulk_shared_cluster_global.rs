#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cp.async.bulk.shared.cluster.global`: Async bulk copy from global to Shared {cta or cluster} memory
///
/// Initiates an asynchronous copy operation from global memory to shared
/// memory or shared_cluster memory.
///
/// The `multicastMask` operand is optional and can be used only when the
/// destination is shared::cluster memory. When it is present, this Op copies
/// data from global memory to shared memory of multiple CTAs in the cluster.
/// Operand `multicastMask` specifies the destination CTAs in the cluster such
/// that each bit position in the 16-bit `multicastMask` operand corresponds to
/// the `nvvm.read.ptx.sreg.ctaid` of the destination CTA.
///
/// The `l2CacheHint` operand is optional, and it is used to specify cache
/// eviction policy that may be used during the memory access.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk)
#[mlir::op("nvvm.cp.async.bulk.shared.cluster.global", format = "$dstMem `,` $srcMem `,` $mbar `,` $size (`multicast_mask` `=` $multicastMask^)? (`l2_cache_hint` `=` $l2CacheHint^)? attr-dict `:` type($dstMem) `,` type($srcMem)", traits(AttrSizedOperandSegments))]
pub struct CpAsyncBulkGlobalToSharedClusterOp<'a> {
    #[slot(dst_mem_ty, name = "dstMem")]
    pub dst_mem: ValueId,
    #[slot(src_mem_ty, name = "srcMem")]
    pub src_mem: ValueId,
    #[slot(mbar_ty)]
    pub mbar: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[slot(multicast_mask_ty, name = "multicastMask")]
    pub multicast_mask: Vec<ValueId>,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    pub dst_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub src_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub mbar_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
    #[dtype(is = i16)]
    pub multicast_mask_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
}
