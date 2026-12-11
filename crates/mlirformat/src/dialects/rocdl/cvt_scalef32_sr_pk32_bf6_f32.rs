use super::*;

/// Scale and convert packed f32 to packed bf6 with stochiastic rounding
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk32.bf6.f32",
    format = "attr-dict $src `,` $seed `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtScaleF32SrPk32Bf6F32Op {
    #[dtype(is = "vector<32xf32>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    pub res: Type<'static>,
}
