use super::*;

/// MLIR wrapper for scaled wmma instructions
#[mlir::op(
    "amdgpu.scaled_wmma",
    format = "$m `` `x` `` $n `` `x` `` $k ` ` `(` $scaleA `*` $sourceA `)` `*` `(` $scaleB `*` $sourceB `)` `+` $destC attr-dict `:` type($scaleA) `,` type($sourceA) `,` type($scaleB) `,` type($sourceB) `,` type($destC)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>(m), ConfinedAttr<I32Attr, IntIsOneOf<16>>(n), ConfinedAttr<I32Attr, IntIsOneOf<128>>(k), ConfinedAttr<I32Attr, IntIsOneOf<0, 16>>(a_first_scale_lane, b_first_scale_lane), AnyTypeOf<(VectorOfLengthAndType<64, (F8E5M2, F8E4M3FN)>, VectorOfLengthAndType<64, (F6E2M3FN, F6E3M2FN)>, VectorOfLengthAndType<64, F4E2M1FN, 128>)>(source_a, source_b), VectorOfLengthAndType<8, F32, 16>(dest_c), VectorOfLengthAndType<4, (F8E8M0FNU, F8E4M3FN), 8>(scale_a, scale_b), VectorOfLengthAndType<8, F32, 16>(dest_d), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d), ScaledWmma(m, source_a, source_b, dest_c, scale_a, a_first_scale_lane, scale_b))
)]
pub struct ScaledWMMAOp {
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
    #[name = "scaleA"]
    pub scale_a: ValueId,
    #[attr(int = "i32")]
    pub a_first_scale_lane: Attribute<'static>,
    #[name = "scaleB"]
    pub scale_b: ValueId,
    #[attr(int = "i32")]
    pub b_first_scale_lane: Attribute<'static>,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
