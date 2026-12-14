use super::*;

/// Scale and convert packed bf16 to packed bf8
#[mlir::op(
    "rocdl.cvt.scalef32.pk8.bf8.bf16",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<8, BF16>(src), F32(scale), FixedVectorOfLengthAndType<2, I32>(res))
)]
pub struct CvtScaleF32Pk8Bf8Bf16Op {
    #[dtype(is = "vector<8xbf16>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
