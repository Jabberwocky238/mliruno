use super::*;

/// TMA asynchronous load
#[mlir::op(
    "nvgpu.tma.async.load",
    format = "$tensorMapDescriptor `[` $coordinates `]` `,` $barriers `[` $mbarId `]` `to` $dst (`multicast_mask` `=` $multicastMask^ )? (`,` `predicate` `=` $predicate^)? attr-dict `:` type($tensorMapDescriptor) `,` type($barriers) `->` type($dst)",
    traits(AttrSizedOperandSegments, TmaAsync(dst, tensor_map_descriptor, coordinates), Writes(dst))
)]
pub struct TmaAsyncLoadOp {
    pub dst: ValueId,
    #[dtype(stripped = "!nvgpu.mbarrier.group")]
    pub barriers: ValueId,
    #[name = "tensorMapDescriptor"]
    #[dtype(stripped = "!nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor: ValueId,
    #[dtype(is = index)]
    pub coordinates: Vec<ValueId>,
    #[name = "mbarId"]
    #[dtype(is = index)]
    pub mbar_id: ValueId,
    #[name = "multicastMask"]
    #[dtype(is = i16)]
    pub multicast_mask: Option<ValueId>,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
