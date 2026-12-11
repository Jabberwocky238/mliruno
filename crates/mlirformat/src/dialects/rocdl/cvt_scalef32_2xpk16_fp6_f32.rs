use super::*;

/// Scale and convert two vector<16xf32> to 32 packed fp6
#[mlir::op(
    "rocdl.cvt.scalef32.2xpk16.fp6.f32",
    format = "attr-dict $src0 `,` $src1 `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtScaleF322xPk16Fp6F32Op {
    #[dtype(is = "vector<16xf32>")]
    pub src0: ValueId,
    #[dtype(is = "vector<16xf32>")]
    pub src1: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
