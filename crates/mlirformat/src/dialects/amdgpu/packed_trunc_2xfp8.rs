use super::*;

/// Round two floats into a packed vector of 8-bit floats
#[mlir::op(
    "amdgpu.packed_trunc_2xfp8",
    format = "attr-dict $sourceA `,` ($sourceB^):(`undef`)? `into` ($existing^):(`undef`)? `[` `word` $wordIndex `]` `:` type($sourceA) `to` type($res) (`into` type($existing)^)?",
    traits(ConfinedAttr<I32Attr, (IntNonNegative, IntMaxValue<1>)>(word_index), F32(source_a, source_b), FixedVectorOfLengthAndType<4, (F8E4M3FNUZ, F8E5M2FNUZ, F8E4M3FN, F8E5M2)>(existing, res), AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, NoMemoryEffect, ExistingMatches(existing, res))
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
