use super::*;

/// TMA asynchronous store
#[mlir::op(
    "nvgpu.tma.async.store",
    format = "$src `to` $tensorMapDescriptor `[` $coordinates `]` (`,` `predicate` `=` $predicate^)? attr-dict `:` type($src) `->` type($tensorMapDescriptor)",
    traits(AttrSizedOperandSegments, TmaAsync(src, tensor_map_descriptor, coordinates), Reads(src), WritesAny)
)]
pub struct TmaAsyncStoreOp {
    pub src: ValueId,
    #[name = "tensorMapDescriptor"]
    #[dtype(stripped = "!nvgpu.tensormap.descriptor")]
    pub tensor_map_descriptor: ValueId,
    #[dtype(is = index)]
    pub coordinates: Vec<ValueId>,
    #[dtype(is = i1)]
    pub predicate: Option<ValueId>,
}
