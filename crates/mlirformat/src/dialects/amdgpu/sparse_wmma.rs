use super::*;

/// MLIR wrapper for gfx12+ sparse wmma instructions
#[mlir::op(
    "amdgpu.sparse_wmma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC `sparse` `(` $sparseIdx `:` type($sparseIdx) `)` attr-dict `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<16>>(m, n), ConfinedAttr<I32Attr, IntIsOneOf<32, 64, 128>>(k), AnyTypeOf<(VectorOfLengthAndType<4, F16, 8, 16>, VectorOfLengthAndType<4, BF16, 8, 16>, VectorOfLengthAndType<4, I8, 8, 32>, VectorOfLengthAndType<8, I<4>, 16>, VectorOfLengthAndType<4, (F8E4M3FN, F8E5M2), 8, 16, 32>, VectorOfLengthAndType<4, (F8E4M3FNUZ, F8E5M2FNUZ), 8, 16, 32>)>(source_a), AnyTypeOf<(VectorOfLengthAndType<8, F16, 16, 32>, VectorOfLengthAndType<8, BF16, 16, 32>, VectorOfLengthAndType<4, I8, 8, 16, 64>, VectorOfLengthAndType<8, I<4>, 16, 32>, VectorOfLengthAndType<4, (F8E4M3FN, F8E5M2), 8, 16, 64>, VectorOfLengthAndType<4, (F8E4M3FNUZ, F8E5M2FNUZ), 8, 16, 64>)>(source_b), AnyTypeOf<(VectorOfLengthAndType<4, F32, 8, 16>, VectorOfLengthAndType<4, F16, 8>, VectorOfLengthAndType<4, BF16, 8>, VectorOfLengthAndType<4, I32, 8>)>(dest_c), FixedVectorOfLengthAndType<4, I8>(sparse_idx), AnyTypeOf<(VectorOfLengthAndType<4, F32, 8, 16>, VectorOfLengthAndType<4, F16, 8>, VectorOfLengthAndType<4, BF16, 8>, VectorOfLengthAndType<4, I32, 8>)>(dest_d), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, AllTypesMatch(dest_c, dest_d), SparseWmma(m, n, k, source_a, source_b, dest_c, wave64))
)]
pub struct SparseWMMAOp {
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
    #[name = "unsignedA"]
    pub unsigned_a: bool,
    #[name = "unsignedB"]
    pub unsigned_b: bool,
    #[name = "reuseA"]
    pub reuse_a: bool,
    #[name = "reuseB"]
    pub reuse_b: bool,
    pub clamp: bool,
    pub wave64: bool,
    #[name = "destD"]
    pub dest_d: Type<'static>,
}
