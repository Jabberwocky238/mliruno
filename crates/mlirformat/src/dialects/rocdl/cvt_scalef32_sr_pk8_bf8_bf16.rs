use super::*;

/// Scale and convert packed bf16 to packed bf8 with stochastic rounding
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk8.bf8.bf16",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<8, BF16>(src), I32(seed), F32(scale), FixedVectorOfLengthAndType<2, I32>(res))
)]
pub struct CvtScaleF32SrPk8Bf8Bf16Op {
    #[dtype(is = "vector<8xbf16>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
