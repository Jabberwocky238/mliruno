use super::*;

/// MLIR wrapper for CDNA sparse mfma (smfmac) instructions
#[mlir::op(
    "amdgpu.sparse_mfma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC `sparse` `(` $sparseIdx `:` type($sparseIdx) `)` attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>(m, n), ConfinedAttr<I32Attr, IntIsOneOf<16, 32, 64, 128>>(k), I32Attr(cbsz, abid), AnyTypeOf<(VectorOfLengthAndType<4, F16, 8>, VectorOfLengthAndType<4, BF16, 8>, VectorOfLengthAndType<8, I8, 16>, VectorOfLengthAndType<8, (F8E4M3FN, F8E5M2), 16>, VectorOfLengthAndType<8, (F8E4M3FNUZ, F8E5M2FNUZ), 16>)>(source_a), AnyTypeOf<(VectorOfLengthAndType<8, F16, 16>, VectorOfLengthAndType<8, BF16, 16>, VectorOfLengthAndType<16, I8, 32>, VectorOfLengthAndType<16, (F8E4M3FN, F8E5M2), 32>, VectorOfLengthAndType<16, (F8E4M3FNUZ, F8E5M2FNUZ), 32>)>(source_b), AnyTypeOf<(VectorOfLengthAndType<4, F32, 16>, VectorOfLengthAndType<4, I32, 16>)>(dest_c), AnyTypeOf<(FixedVectorOfLengthAndType<4, I8>, FixedVectorOfLengthAndType<2, I16>, I32)>(sparse_idx), AnyTypeOf<(VectorOfLengthAndType<4, F32, 16>, VectorOfLengthAndType<4, I32, 16>)>(dest_d), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d), SparseMfma(m, n, k, source_a, source_b, dest_c, sparse_idx, cbsz, abid))
)]
pub struct SparseMFMAOp {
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
    #[name = "sparseIdx"]
    pub sparse_idx: ValueId,
    #[attr(int = "i32", default = "0")]
    pub cbsz: Option<Attribute<'static>>,
    #[attr(int = "i32", default = "0")]
    pub abid: Option<Attribute<'static>>,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
