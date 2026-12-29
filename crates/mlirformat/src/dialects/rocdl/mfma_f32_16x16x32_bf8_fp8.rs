use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.mfma.f32.16x16x32.bf8.fp8",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(I64(a), I64(b), FixedVectorOfLengthAndType<4, F32>(c), FixedVectorOfLengthAndType<4, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaF3216x16x32Bf8Fp8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attr,
    #[attr(int = "i32")]
    pub abid: Attr,
    #[attr(dialect = "rocdl<mfma_perm_b")]
    pub blgp: Attr,
    pub res: Ty,
}
