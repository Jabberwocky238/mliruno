use super::*;

/// Raw Buffer Store, exposing GCN features
#[mlir::op(
    "amdgpu.raw_buffer_store",
    format = "attr-dict $value `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) (`,` type($indices)^)?",
    traits(BoolAttr(bounds_check), I32Attr(index_offset), I32(indices, sgpr_offset), AttrSizedOperandSegments, RawBuffer(memref, indices), Writes(memref))
)]
pub struct RawBufferStoreOp {
    pub value: ValueId,
    pub memref: ValueId,
    pub indices: Vec<ValueId>,
    #[name = "boundsCheck"]
    #[attr(default = "true")]
    pub bounds_check: Option<Attribute<'static>>,
    #[name = "indexOffset"]
    #[attr(int = "i32")]
    pub index_offset: Option<Attribute<'static>>,
    #[name = "sgprOffset"]
    #[dtype(is = i32)]
    pub sgpr_offset: Option<ValueId>,
}
