use super::*;

/// Scale and convert packed bf16 to packed bf6
#[mlir::op(
    "rocdl.cvt.scalef32.pk32.bf6.bf16",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<32, BF16>(src), F32(scale), FixedVectorOfLengthAndType<6, I32>(res))
)]
pub struct CvtScaleF32Pk32Bf6Bf16Op {
    #[dtype(is = "vector<32xbf16>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
