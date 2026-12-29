use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.mfma.f32.32x32x16.bf8.fp8",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(I64(a), I64(b), FixedVectorOfLengthAndType<16, F32>(c), FixedVectorOfLengthAndType<16, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaF3232x32x16Bf8Fp8Op {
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
