use super::*;

#[mlir::op(
    "rocdl.mfma.f32.32x32x4.xf32",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<2, F32>(a), FixedVectorOfLengthAndType<2, F32>(b), FixedVectorOfLengthAndType<16, F32>(c), FixedVectorOfLengthAndType<16, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaF3232x32x4Xf32Op {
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
