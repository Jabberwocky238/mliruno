use super::*;

/// Raw Buffer Floating-point Atomic Add (MI-* only)
#[mlir::op(
    "amdgpu.raw_buffer_atomic_fadd",
    format = "attr-dict $value `->` $memref `[` $indices `]` (`sgprOffset` $sgprOffset^)? `:` type($value) `->` type($memref) `,` type($indices)",
    traits(BoolAttr(bounds_check), I32Attr(index_offset), AnyTypeOf<(F32, VectorOfLengthAndType<2, (F16, BF16)>)>(value), I32(indices, sgpr_offset), AnyTypeOf<(F32, VectorOfLengthAndType<2, (F16, BF16)>)>(old_value), AttrSizedOperandSegments, AllTypesMatch(old_value, value), RawBuffer(memref, indices), Reads(memref), Writes(memref))
)]
pub struct RawBufferAtomicFaddOp {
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
    pub old_value: Type<'static>,
}
