use super::*;

/// Scale and convert packed f16 to packed fp6
#[mlir::op(
    "rocdl.cvt.scalef32.pk16.fp6.f16",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtScaleF32Pk16Fp6F16Op {
    #[dtype(is = "vector<16xf16>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
