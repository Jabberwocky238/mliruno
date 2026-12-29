use super::*;

use crate::dialects::llvm::LlvmPtr;

#[mlir::op(
    "nvvm.cp.async.bulk.tensor.global.shared.cta",
    format = "$tmaDescriptor `,` $srcMem `,` `box` `[`$coordinates `]` (`l2_cache_hint` `=` $l2CacheHint^ )? (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tmaDescriptor) `,` type($srcMem)",
    traits(LLVM_PointerInAddressSpace<0>(tma_descriptor), LLVM_PointerInAddressSpace<3>(src_mem), I32(coordinates), I64(l2_cache_hint), I1(predicate), TensorStore(coordinates, l2_cache_hint, mode, predicate))
)]
pub struct CpAsyncBulkTensorSharedCTAToGlobalOp {
    #[name = "tmaDescriptor"]
    #[dtype(stripped = LlvmPtr)]
    pub tma_descriptor: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = LlvmPtr)]
    pub src_mem: ValueId,
    #[dtype(is = i32)]
    pub coordinates: Vec<ValueId>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
    #[attr(default = "tile")]
    pub mode: Option<TMAStoreMode>,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
