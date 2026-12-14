use super::*;

#[mlir::op(
    "rocdl.mfma.i32.16x16x64.i8",
    format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<4, I32>(a), FixedVectorOfLengthAndType<4, I32>(b), FixedVectorOfLengthAndType<4, I32>(c), FixedVectorOfLengthAndType<4, I32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct MfmaI3216x16x64I8Op {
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
