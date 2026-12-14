use super::*;

/// Raw Buffer Unsigned Integer Atomic Min
#[mlir::op(
    "amdgpu.raw_buffer_atomic_umin",
    format = "attr-dict $value `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) `,` type($indices)",
    traits(BoolAttr(bounds_check), I32Attr(index_offset), I32(value, indices, sgpr_offset, old_value), AttrSizedOperandSegments, AllTypesMatch(old_value, value), RawBuffer(memref, indices), Reads(memref), Writes(memref))
)]
pub struct RawBufferAtomicUminOp {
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
    #[name = "oldValue"]
    #[dtype(is = i32)]
    pub old_value: Type<'static>,
}
