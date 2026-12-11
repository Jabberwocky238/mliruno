use super::*;

/// Round two floats into a packed vector of 8-bit floats
#[mlir::op(
    "amdgpu.packed_trunc_2xfp8",
    format = "attr-dict $sourceA `,` ($sourceB^):(`undef`)? `into` ($existing^):(`undef`)? `[` `word` $wordIndex `]` `:` type($sourceA) `to` type($res) (`into` type($existing)^)?",
    traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct PackedTrunc2xFp8Op {
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    #[dtype(is = f32)]
    pub source_b: Option<ValueId>,
    #[name = "wordIndex"]
    #[attr(int = "i32")]
    pub word_index: Attribute<'static>,
    pub existing: Option<ValueId>,
    pub res: Type<'static>,
}
