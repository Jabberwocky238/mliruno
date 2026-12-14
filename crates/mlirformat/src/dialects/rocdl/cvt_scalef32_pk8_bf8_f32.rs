use super::*;

/// Scale and convert packed f32 to packed bf8
#[mlir::op(
    "rocdl.cvt.scalef32.pk8.bf8.f32",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<8, F32>(src), F32(scale), FixedVectorOfLengthAndType<2, I32>(res))
)]
pub struct CvtScaleF32Pk8Bf8F32Op {
    #[dtype(is = "vector<8xf32>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
