use super::*;

/// Scale and convert packed f32 to packed fp8 with stochastic rounding
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk8.fp8.f32",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<8, F32>(src), I32(seed), F32(scale), FixedVectorOfLengthAndType<2, I32>(res))
)]
pub struct CvtScaleF32SrPk8Fp8F32Op {
    #[dtype(is = "vector<8xf32>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
