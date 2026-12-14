use super::*;

/// Round two floats into a packed vector of floats
#[mlir::op(
    "amdgpu.packed_scaled_trunc",
    format = "attr-dict $source `into` ($existing^):(`undef`)? `[` $index `]` `,` $scale `:` type($source) `to` type($res) (`into` type($existing)^)?",
    traits(ConfinedAttr<I32Attr, (IntNonNegative, IntMaxValue<7>)>(index), VectorOfLengthAndType<1, (F32, F16, BF16), 2>(source), F32(scale), AnyTypeOf<(FixedVectorOfLengthAndType<4, (F8E5M2, F8E4M3FN)>, FixedVectorOfLengthAndType<8, F4E2M1FN>)>(existing, res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ExistingMatches(existing, res))
)]
pub struct PackedScaledTruncOp {
    pub source: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'static>,
    pub existing: Option<ValueId>,
    pub res: Type<'static>,
}
