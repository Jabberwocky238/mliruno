use super::*;

use crate::dialects::llvm::LlvmPtr;

#[mlir::op(
    "nvvm.cp.async.bulk.tensor.prefetch",
    format = "$tmaDescriptor `,` `box` `[`$coordinates `]` (`im2col` `[` $im2colOffsets^ `]` )? (`l2_cache_hint` `=` $l2CacheHint^ )? attr-dict `:` type($tmaDescriptor)",
    traits(LLVM_PointerInAddressSpace<0>(tma_descriptor), I32(coordinates), I16(im2col_offsets), I64(l2_cache_hint), TensorPrefetch(coordinates, im2col_offsets, mode))
)]
pub struct CpAsyncBulkTensorPrefetchOp {
    #[name = "tmaDescriptor"]
    #[dtype(stripped = LlvmPtr)]
    pub tma_descriptor: ValueId,
    #[dtype(is = i32)]
    pub coordinates: Vec<ValueId>,
    #[name = "im2colOffsets"]
    #[dtype(is = i16)]
    pub im2col_offsets: Vec<ValueId>,
    #[attr(default = "tile")]
    pub mode: Option<TMALoadMode>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
}
