use super::*;

/// Scale and convert packed f16 to packed bf6 with stochiastic rounding
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk32.bf6.f16",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<32, F16>(src), I32(seed), F32(scale), FixedVectorOfLengthAndType<6, I32>(res))
)]
pub struct CvtScaleF32SrPk32Bf6F16Op {
    #[dtype(is = "vector<32xf16>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
