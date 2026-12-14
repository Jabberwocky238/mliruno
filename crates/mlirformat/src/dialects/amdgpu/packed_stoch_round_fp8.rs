use super::*;

/// Round float stochiastically into a packed vector of 8-bit floats
#[mlir::op(
    "amdgpu.packed_stoch_round_fp8",
    format = "attr-dict $source `+` $stochiasticParam `into` ($existing^):(`undef`)? `[` $storeIndex `]` `:` type($source) `to` type($res) (`into` type($existing)^)?",
    traits(ConfinedAttr<I32Attr, (IntNonNegative, IntMaxValue<3>)>(store_index), F32(source), I32(stochiastic_param), FixedVectorOfLengthAndType<4, (F8E4M3FNUZ, F8E5M2FNUZ, F8E4M3FN, F8E5M2)>(existing, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ExistingMatches(existing, res))
)]
pub struct PackedStochRoundFp8Op {
    pub source: ValueId,
    #[name = "stochiasticParam"]
    #[dtype(is = i32)]
    pub stochiastic_param: ValueId,
    #[name = "storeIndex"]
    #[attr(int = "i32")]
    pub store_index: Attribute<'static>,
    pub existing: Option<ValueId>,
    pub res: Type<'static>,
}
