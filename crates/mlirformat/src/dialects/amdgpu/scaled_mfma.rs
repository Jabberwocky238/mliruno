use super::*;

/// MLIR wrapper for CDNA scaled mfma instructions
#[mlir::op(
    "amdgpu.scaled_mfma",
    format = "$m `` `x` `` $n `` `x` `` $k ` ` `(` $scalesA `[` $scalesIdxA `]` `*` $sourceA `)` `*` `(` $scalesB `[` $scalesIdxB `]` `*` $sourceB `)` `+` $destC attr-dict `:` type($scalesA) `,` type($sourceA) `,` type($scalesB) `,` type($sourceB) `,` type($destC)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>(m, n), ConfinedAttr<I32Attr, IntIsOneOf<64, 128>>(k), ConfinedAttr<I32Attr, (IntNonNegative, IntMaxValue<3>)>(scales_idx_a, scales_idx_b), AnyTypeOf<(VectorOfLengthAndType<32, (F8E5M2, F8E4M3FN)>, VectorOfLengthAndType<32, (F6E2M3FN, F6E3M2FN, F4E2M1FN)>)>(source_a, source_b), VectorOfLengthAndType<4, F32, 16>(dest_c), AnyTypeOf<(F8E8M0FNU, FixedVectorOfLengthAndType<4, F8E8M0FNU>)>(scales_a, scales_b), VectorOfLengthAndType<4, F32, 16>(dest_d), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d))
)]
pub struct ScaledMFMAOp {
    #[attr(int = "i32")]
    pub m: Attribute<'static>,
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
    #[attr(int = "i32")]
    pub k: Attribute<'static>,
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    pub source_b: ValueId,
    #[name = "destC"]
    pub dest_c: ValueId,
    #[name = "scalesA"]
    pub scales_a: ValueId,
    #[name = "scalesB"]
    pub scales_b: ValueId,
    #[name = "scalesIdxA"]
    #[attr(int = "i32")]
    pub scales_idx_a: Attribute<'static>,
    #[name = "scalesIdxB"]
    #[attr(int = "i32")]
    pub scales_idx_b: Attribute<'static>,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
