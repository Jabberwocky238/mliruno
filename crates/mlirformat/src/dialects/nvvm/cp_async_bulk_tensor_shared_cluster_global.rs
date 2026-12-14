use super::*;

#[mlir::op(
    "nvvm.cp.async.bulk.tensor.shared.cluster.global",
    format = "$dstMem `,` $tmaDescriptor `,` $mbar `,` `box` `[`$coordinates `]` (`im2col` `[` $im2colOffsets^ `]` )? (`multicast_mask` `=` $multicastMask^ )? (`l2_cache_hint` `=` $l2CacheHint^ )? (`predicate` `=` $predicate^)? attr-dict `:` type($dstMem) `,` type($tmaDescriptor)",
    traits(BoolAttr(is_cta_only), AnyTypeOf<(LLVM_PointerInAddressSpace<3>, LLVM_PointerInAddressSpace<7>)>(dst_mem), LLVM_PointerInAddressSpace<0>(tma_descriptor), I32(coordinates), LLVM_PointerInAddressSpace<3>(mbar), I16(im2col_offsets, multicast_mask), I64(l2_cache_hint), I1(predicate), AttrSizedOperandSegments, TensorLoad(dst_mem, coordinates, im2col_offsets, multicast_mask, mode, is_cta_only, group, predicate))
)]
pub struct CpAsyncBulkTensorGlobalToSharedClusterOp {
    #[name = "dstMem"]
    pub dst_mem: ValueId,
    #[name = "tmaDescriptor"]
    #[dtype(stripped = "!llvm.ptr")]
    pub tma_descriptor: ValueId,
    #[dtype(is = i32)]
    pub coordinates: Vec<ValueId>,
    pub mbar: ValueId,
    #[name = "im2colOffsets"]
    #[dtype(is = i16)]
    pub im2col_offsets: Vec<ValueId>,
    #[name = "multicastMask"]
    #[dtype(is = i16)]
    pub multicast_mask: Option<ValueId>,
    #[name = "l2CacheHint"]
    #[dtype(is = i64)]
    pub l2_cache_hint: Option<ValueId>,
    #[attr(dialect = "nvvm.tma_load_mode", default = "<TILE>")]
    pub mode: Option<Attribute<'static>>,
    #[name = "isCTAOnly"]
    #[attr(default = "false")]
    pub is_cta_only: Option<Attribute<'static>>,
    #[attr(dialect = "nvvm.cta_group")]
    pub group: Option<Attribute<'static>>,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
