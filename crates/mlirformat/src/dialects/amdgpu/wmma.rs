use super::*;

/// MLIR wrapper for wmma instructions
#[mlir::op(
    "amdgpu.wmma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<16>>(m, n), ConfinedAttr<I32Attr, IntIsOneOf<4, 16, 32, 64, 128>>(k), ConfinedAttr<I32Attr, IntIsOneOf<0, 1>>(subword_offset), AnyTypeOf<(VectorOfLengthAndType<2, F32>, VectorOfLengthAndType<4, (F16, BF16), 8, 16>, VectorOfLengthAndType<4, (I8, SI<8>, UI<8>), 8, 16, 32>, VectorOfLengthAndType<4, (F8E4M3FN, F8E5M2), 8, 32, 64>, VectorOfLengthAndType<4, (I<4>, SI<4>, UI<4>), 8, 16>)>(source_a, source_b), AnyTypeOf<(VectorOfLengthAndType<4, (F32, I32), 8>, VectorOfLengthAndType<4, (F16, BF16), 8, 16>)>(dest_c, dest_d), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d), Wmma(source_a, source_b, dest_c, unsigned_a, unsigned_b, clamp))
)]
pub struct WMMAOp {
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
    #[name = "subwordOffset"]
    #[attr(int = "i32", default = "0")]
    pub subword_offset: Option<Attribute<'static>>,
    #[name = "unsignedA"]
    pub unsigned_a: bool,
    #[name = "unsignedB"]
    pub unsigned_b: bool,
    pub clamp: bool,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
