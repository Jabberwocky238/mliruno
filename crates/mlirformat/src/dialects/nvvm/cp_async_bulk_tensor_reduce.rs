use super::*;

use crate::dialects::llvm::LlvmPtr;

#[mlir::op(
    "nvvm.cp.async.bulk.tensor.reduce",
    format = "$tmaDescriptor `,` $srcMem `,` `box` `[`$coordinates `]` (`l2_cache_hint` `=` $l2CacheHint^ )? attr-dict `:` type($tmaDescriptor) `,` type($srcMem)",
    traits(LLVM_AnyPointer(tma_descriptor), LLVM_PointerInAddressSpace<3>(src_mem), I32(coordinates), I64(l2_cache_hint), TensorReduce(mode, coordinates))
)]
pub struct CpAsyncBulkTensorReduceOp {
    #[name = "tmaDescriptor"]
    #[dtype(stripped = LlvmPtr)]
    pub tma_descriptor: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = LlvmPtr)]
    pub src_mem: ValueId,
    #[name = "redKind"]
    pub red_kind: TMAReduxKind,
    #[attr(default = "tile")]
    pub mode: Option<TMAStoreMode>,
    #[dtype(is = i32)]
    pub coordinates: Vec<ValueId>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
}
