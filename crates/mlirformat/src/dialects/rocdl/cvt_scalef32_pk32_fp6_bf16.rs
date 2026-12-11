use super::*;

/// Scale and convert packed bf16 to packed fp6
#[mlir::op(
    "rocdl.cvt.scalef32.pk32.fp6.bf16",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtScaleF32Pk32Fp6Bf16Op {
    #[dtype(is = "vector<32xbf16>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
