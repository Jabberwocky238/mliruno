use super::*;

/// Scale and convert packed f32 to packed bf6
#[mlir::op(
    "rocdl.cvt.scalef32.pk16.bf6.f32",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<16, F32>(src), F32(scale), FixedVectorOfLengthAndType<3, I32>(res))
)]
pub struct CvtScaleF32Pk16Bf6F32Op {
    #[dtype(is = "vector<16xf32>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
