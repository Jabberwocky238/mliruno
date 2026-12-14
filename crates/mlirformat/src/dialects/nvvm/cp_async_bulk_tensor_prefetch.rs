use super::*;

#[mlir::op(
    "nvvm.cp.async.bulk.tensor.prefetch",
    format = "$tmaDescriptor `,` `box` `[`$coordinates `]` (`im2col` `[` $im2colOffsets^ `]` )? (`l2_cache_hint` `=` $l2CacheHint^ )? attr-dict `:` type($tmaDescriptor)",
    traits(LLVM_PointerInAddressSpace<0>(tma_descriptor), I32(coordinates), I16(im2col_offsets), I64(l2_cache_hint), AttrSizedOperandSegments, TensorPrefetch(coordinates, im2col_offsets, mode))
)]
pub struct CpAsyncBulkTensorPrefetchOp {
    #[name = "tmaDescriptor"]
    #[dtype(stripped = "!llvm.ptr")]
    pub tma_descriptor: ValueId,
    #[dtype(is = i32)]
    pub coordinates: Vec<ValueId>,
    #[name = "im2colOffsets"]
    #[dtype(is = i16)]
    pub im2col_offsets: Vec<ValueId>,
    #[attr(dialect = "nvvm.tma_load_mode", default = "<TILE>")]
    pub mode: Option<Attribute<'static>>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
}
