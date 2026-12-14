use super::*;

/// Scaled convert two fp8to two f32
#[mlir::op(
    "rocdl.cvt.scalef32.pk.f32.fp8",
    format = "attr-dict $src `[` $srcLoHiSel `]` `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(src), F32(scale), FixedVectorOfLengthAndType<2, F32>(res), I1Attr(src_lo_hi_sel))
)]
pub struct CvtScaleF32PkF32Fp8Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "srcLoHiSel"]
    #[attr(int = "i1")]
    pub src_lo_hi_sel: Attribute<'static>,
    pub res: Type<'static>,
}
