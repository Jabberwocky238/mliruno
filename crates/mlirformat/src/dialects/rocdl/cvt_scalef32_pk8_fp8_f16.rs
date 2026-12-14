use super::*;

/// Scale and convert packed f16 to packed fp8
#[mlir::op(
    "rocdl.cvt.scalef32.pk8.fp8.f16",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<8, F16>(src), F32(scale), FixedVectorOfLengthAndType<2, I32>(res))
)]
pub struct CvtScaleF32Pk8Fp8F16Op {
    #[dtype(is = "vector<8xf16>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
