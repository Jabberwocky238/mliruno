use super::*;

/// Scale and convert packed bf6 to packed bf16
#[mlir::op(
    "rocdl.cvt.scalef32.pk32.bf16.bf6",
    format = "attr-dict $src `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<6, I32>(src), F32(scale), FixedVectorOfLengthAndType<32, BF16>(res))
)]
pub struct CvtScaleF32Pk32Bf16Bf6Op {
    #[dtype(is = "vector<6xi32>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
