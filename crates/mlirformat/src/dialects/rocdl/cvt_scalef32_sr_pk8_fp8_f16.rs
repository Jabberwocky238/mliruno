use super::*;

/// Scale and convert packed f16 to packed fp8 with stochastic rounding
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk8.fp8.f16",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtScaleF32SrPk8Fp8F16Op {
    #[dtype(is = "vector<8xf16>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
