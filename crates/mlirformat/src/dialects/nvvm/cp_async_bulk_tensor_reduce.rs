use super::*;

#[mlir::op(
    "nvvm.cp.async.bulk.tensor.reduce",
    format = "$tmaDescriptor `,` $srcMem `,` `box` `[`$coordinates `]` (`l2_cache_hint` `=` $l2CacheHint^ )? attr-dict `:` type($tmaDescriptor) `,` type($srcMem)",
    traits(LLVM_AnyPointer(tma_descriptor), LLVM_PointerInAddressSpace<3>(src_mem), I32(coordinates), I64(l2_cache_hint), AttrSizedOperandSegments, TensorReduce(mode, coordinates))
)]
pub struct CpAsyncBulkTensorReduceOp {
    #[name = "tmaDescriptor"]
    #[dtype(stripped = "!llvm.ptr")]
    pub tma_descriptor: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = "!llvm.ptr")]
    pub src_mem: ValueId,
    #[name = "redKind"]
    #[attr(dialect = "nvvm.tma_redux_kind")]
    pub red_kind: Attribute<'static>,
    #[attr(dialect = "nvvm.tma_store_mode", default = "<TILE>")]
    pub mode: Option<Attribute<'static>>,
    #[dtype(is = i32)]
    pub coordinates: Vec<ValueId>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
}
