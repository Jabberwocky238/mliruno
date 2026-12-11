use super::*;

/// Scale and convert packed fp6 to packed bf16
#[mlir::op(
    "rocdl.cvt.scalef32.pk32.bf16.fp6",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtScaleF32Pk32Bf16Fp6Op {
    #[dtype(is = "vector<6xi32>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
