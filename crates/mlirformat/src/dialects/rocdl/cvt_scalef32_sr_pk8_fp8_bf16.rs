use super::*;

/// Scale and convert packed bf16 to packed fp8 with stochastic rounding
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk8.fp8.bf16",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtScaleF32SrPk8Fp8Bf16Op {
    #[dtype(is = "vector<8xbf16>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
