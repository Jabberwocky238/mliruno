use super::*;

/// MLIR wrapper for CDNA mfma instructions
#[mlir::op(
    "amdgpu.mfma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC attr-dict `blgp` `=` $blgp `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<4, 16, 32>>(m, n), ConfinedAttr<I32Attr, IntIsOneOf<1, 2, 4, 8, 16, 32, 64, 128>>(k), ConfinedAttr<I32Attr, IntIsOneOf<1, 2, 4, 16>>(blocks), I32Attr(cbsz, abid), AnyTypeOf<((F32, F64, I32, I64, VectorOfLengthAndType<2, F32>, VectorOfLengthAndType<4, F16, 8>, VectorOfLengthAndType<2, BF16, 4, 8>, VectorOfLengthAndType<4, I8, 8, 16>), (VectorOfLengthAndType<8, (F8E5M2FNUZ, F8E4M3FNUZ)>, VectorOfLengthAndType<8, (F8E5M2, F8E4M3FN), 32>, VectorOfLengthAndType<32, (F6E2M3FN, F6E3M2FN, F4E2M1FN)>))>(source_a, source_b), AnyTypeOf<(F64, VectorOfLengthAndType<4, F32, 16, 32>, VectorOfLengthAndType<4, I32, 16, 32>, VectorOfLengthAndType<4, F64>)>(dest_c, dest_d), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d), Mfma(m, n, k, blocks, source_a, source_b, dest_c, cbsz, abid, blgp, negate_a, negate_b, negate_c))
)]
pub struct MFMAOp {
    #[attr(int = "i32")]
    pub m: Attribute<'static>,
    #[attr(int = "i32")]
    pub n: Attribute<'static>,
    #[attr(int = "i32")]
    pub k: Attribute<'static>,
    #[attr(int = "i32", default = "1")]
    pub blocks: Option<Attribute<'static>>,
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    pub source_b: ValueId,
    #[name = "destC"]
    pub dest_c: ValueId,
    #[attr(int = "i32", default = "0")]
    pub cbsz: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "0")]
    pub abid: Option<Attribute<'static>>,
    #[attr(dialect = "rocdl<mfma_perm_b", default = "none")]
    pub blgp: Option<Attribute<'static>>,
    #[name = "reducePrecision"]
    pub reduce_precision: bool,
    #[name = "negateA"]
    pub negate_a: bool,
    #[name = "negateB"]
    pub negate_b: bool,
    #[name = "negateC"]
    pub negate_c: bool,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
