use super::*;

#[mlir::op(
    "nvvm.cp.async.bulk.tensor.global.shared.cta",
    format = "$tmaDescriptor `,` $srcMem `,` `box` `[`$coordinates `]` (`l2_cache_hint` `=` $l2CacheHint^ )? (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tmaDescriptor) `,` type($srcMem)",
    traits(LLVM_PointerInAddressSpace<0>(tma_descriptor), LLVM_PointerInAddressSpace<3>(src_mem), I32(coordinates), I64(l2_cache_hint), I1(predicate), AttrSizedOperandSegments, TensorStore(coordinates, l2_cache_hint, mode, predicate))
)]
pub struct CpAsyncBulkTensorSharedCTAToGlobalOp {
    #[name = "tmaDescriptor"]
    #[dtype(stripped = "!llvm.ptr")]
    pub tma_descriptor: ValueId,
    #[name = "srcMem"]
    #[dtype(stripped = "!llvm.ptr")]
    pub src_mem: ValueId,
    #[dtype(is = i32)]
    pub coordinates: Vec<ValueId>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
    #[attr(dialect = "nvvm.tma_store_mode", default = "<TILE>")]
    pub mode: Option<Attribute<'static>>,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
