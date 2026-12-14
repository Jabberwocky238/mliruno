use super::*;

#[mlir::op(
    "rocdl.smfmac.f32.32x32x64.fp8.bf8",
    format = "$a `,` $b `,` $c `,` $index `,` $cbsz `,` $abid attr-dict `:` functional-type(operands, $res)",
    traits(FixedVectorOfLengthAndType<4, I32>(a), FixedVectorOfLengthAndType<8, I32>(b), FixedVectorOfLengthAndType<16, F32>(c), I32(index), FixedVectorOfLengthAndType<16, F32>(res), I32Attr(cbsz), I32Attr(abid))
)]
pub struct SmfmacF3232x32x64Fp8Bf8Op {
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
