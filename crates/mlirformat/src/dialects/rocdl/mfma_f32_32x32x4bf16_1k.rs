use super::*;

#[mlir::op(
    "rocdl.mfma.f32.32x32x4bf16.1k",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<4, I16>(a), FixedVectorOfLengthAndType<4, I16>(b), FixedVectorOfLengthAndType<32, F32>(c), FixedVectorOfLengthAndType<32, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaF3232x32x4bf161kOp {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attribute<'static>,
    #[attr(int = "i32")]
    pub abid: Attribute<'static>,
    #[attr(dialect = "rocdl<mfma_perm_b")]
    pub blgp: Attribute<'static>,
    pub res: Type<'static>,
}
