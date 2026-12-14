use super::*;

#[mlir::op(
    "rocdl.mfma.f32.32x32x4f16",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<4, F16>(a), FixedVectorOfLengthAndType<4, F16>(b), FixedVectorOfLengthAndType<32, F32>(c), FixedVectorOfLengthAndType<32, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaF3232x32x4f16Op {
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
