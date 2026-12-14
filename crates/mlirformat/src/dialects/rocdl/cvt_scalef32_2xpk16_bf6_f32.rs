use super::*;

/// Scale and convert two vector<16xf32> to 32 packed bf6
#[mlir::op(
    "rocdl.cvt.scalef32.2xpk16.bf6.f32",
    format = "attr-dict $src0 `,` $src1 `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<16, F32>(src0), FixedVectorOfLengthAndType<16, F32>(src1), F32(scale), FixedVectorOfLengthAndType<6, I32>(res))
)]
pub struct CvtScaleF322xPk16Bf6F32Op {
    #[dtype(is = "vector<16xf32>")]
    pub src0: ValueId,
    #[dtype(is = "vector<16xf32>")]
    pub src1: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
