use super::*;

use mlircontext::Attr;

#[mlir::op(
    "rocdl.mfma.f32.16x16x16bf16.1k",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<4, I16>(a), FixedVectorOfLengthAndType<4, I16>(b), FixedVectorOfLengthAndType<4, F32>(c), FixedVectorOfLengthAndType<4, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaF3216x16x16bf161kOp {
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
