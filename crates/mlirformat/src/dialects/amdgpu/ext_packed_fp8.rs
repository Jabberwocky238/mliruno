use super::*;

/// Extend a fp8 value to a float or a vector of packed fp8 values to two floats
#[mlir::op(
    "amdgpu.ext_packed_fp8",
    format = "attr-dict $source `[` $index `]` `:` type($source) `to` type($res)",
    traits(ConfinedAttr<I32Attr, (IntNonNegative, IntMaxValue<3>)>(index), AnyTypeOf<(F8E5M2FNUZ, F8E4M3FNUZ, F8E5M2, F8E4M3FN, VectorOfLengthAndType<1, (F8E5M2FNUZ, F8E4M3FNUZ, F8E5M2, F8E4M3FN), 2, 3, 4>)>(source), AnyTypeOf<(F32, FixedVectorOfLengthAndType<2, F32>)>(res), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct ExtPackedFp8Op {
    pub source: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'static>,
    pub res: Type<'static>,
}
