use super::*;

/// Scale and convert packed bf16 to packed fp6
#[mlir::op(
    "rocdl.cvt.scalef32.pk16.fp6.bf16",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<16, BF16>(src), F32(scale), FixedVectorOfLengthAndType<3, I32>(res))
)]
pub struct CvtScaleF32Pk16Fp6Bf16Op {
    #[dtype(is = "vector<16xbf16>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
