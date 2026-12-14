use super::*;

/// Raw Buffer load, exposing GCN features
#[mlir::op(
    "amdgpu.raw_buffer_load",
    format = "attr-dict $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($memref) (`,` type($indices)^)? `->` type($value)",
    traits(BoolAttr(bounds_check), I32Attr(index_offset), I32(indices, sgpr_offset), AttrSizedOperandSegments, RawBuffer(memref, indices), Reads(memref))
)]
pub struct RawBufferLoadOp {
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
    pub value: Type<'static>,
}
