use super::*;

/// Scale and convert packed bf16 to packed fp4 with stochastic rounding
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk8.fp4.bf16",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<8, BF16>(src), I32(seed), F32(scale), I32(res))
)]
pub struct CvtScaleF32SrPk8Fp4Bf16Op {
    #[dtype(is = "vector<8xbf16>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
