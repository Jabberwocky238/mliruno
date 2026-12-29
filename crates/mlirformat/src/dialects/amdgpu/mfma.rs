use crate::dialects::rocdl::MFMAPermB;
use super::*;

use mlircontext::Attr;

/// MLIR wrapper for CDNA mfma instructions
#[mlir::op(
    "amdgpu.mfma",
    format = "$m `` `x` `` $n `` `x` `` $k $sourceA `*` $sourceB `+` $destC attr-dict `blgp` `=` $blgp `:` type($sourceA) `,` type($sourceB) `,` type($destC)",
    traits(ConfinedAttr<I32Attr, IntIsOneOf<4, 16, 32>>(m, n), ConfinedAttr<I32Attr, IntIsOneOf<1, 2, 4, 8, 16, 32, 64, 128>>(k), ConfinedAttr<I32Attr, IntIsOneOf<1, 2, 4, 16>>(blocks), I32Attr(cbsz, abid), AnyTypeOf<((F32, F64, I32, I64, VectorOfLengthAndType<2, F32>, VectorOfLengthAndType<4, F16, 8>, VectorOfLengthAndType<2, BF16, 4, 8>, VectorOfLengthAndType<4, I8, 8, 16>), (VectorOfLengthAndType<8, (F8E5M2FNUZ, F8E4M3FNUZ)>, VectorOfLengthAndType<8, (F8E5M2, F8E4M3FN), 32>, VectorOfLengthAndType<32, (F6E2M3FN, F6E3M2FN, F4E2M1FN)>))>(source_a, source_b), AnyTypeOf<(F64, VectorOfLengthAndType<4, F32, 16, 32>, VectorOfLengthAndType<4, I32, 16, 32>, VectorOfLengthAndType<4, F64>)>(dest_c, dest_d), Pure, AllTypesMatch(dest_c, dest_d), Mfma(m, n, k, blocks, source_a, source_b, dest_c, cbsz, abid, blgp, negate_a, negate_b, negate_c))
)]
pub struct MFMAOp {
    #[attr(int = "i32")]
    pub m: Attr,
    #[attr(int = "i32")]
    pub n: Attr,
    #[attr(int = "i32")]
    pub k: Attr,
    #[attr(int = "i32", default = "1")]
    pub blocks: Option<Attr>,
    #[name = "sourceA"]
    pub source_a: ValueId,
    #[name = "sourceB"]
    pub source_b: ValueId,
    #[name = "destC"]
    pub dest_c: ValueId,
    #[attr(int = "i32", default = "0")]
    pub cbsz: Option<Attr>,
    #[attr(int = "i32", default = "0")]
    pub abid: Option<Attr>,
    #[attr(default = "none")]
    pub blgp: Option<MFMAPermB>,
    #[name = "reducePrecision"]
    pub reduce_precision: bool,
    #[name = "negateA"]
    pub negate_a: bool,
    #[name = "negateB"]
    pub negate_b: bool,
    #[name = "negateC"]
    pub negate_c: bool,
    #[name = "destD"]
    pub dest_d: Ty,
}
