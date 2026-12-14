use super::*;

/// Raw Buffer Atomic compare-and-swap
#[mlir::op(
    "amdgpu.raw_buffer_atomic_cmpswap",
    format = "attr-dict $src `,` $cmp `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) `,` type($indices)",
    traits(BoolAttr(bounds_check), I32Attr(index_offset), I32(indices, sgpr_offset), AttrSizedOperandSegments, AllTypesMatch(src, cmp, value), RawBuffer(memref, indices), Reads(memref), Writes(memref))
)]
pub struct RawBufferAtomicCmpswapOp {
    pub src: ValueId,
    pub cmp: ValueId,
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
