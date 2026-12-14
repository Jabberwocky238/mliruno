use super::*;

#[mlir::op(
    "rocdl.smfmac.f32.16x16x128.bf8.fp8",
    format = "$a `,` $b `,` $c `,` $index `,` $cbsz `,` $abid attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<4, I32>(a), FixedVectorOfLengthAndType<8, I32>(b), FixedVectorOfLengthAndType<4, F32>(c), I32(index), FixedVectorOfLengthAndType<4, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct SmfmacF3216x16x128Bf8Fp8Op {
    pub a: ValueId,
    pub b: ValueId,
    pub c: ValueId,
    pub index: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attribute<'static>,
    #[attr(int = "i32")]
    pub abid: Attribute<'static>,
    pub res: Type<'static>,
}
