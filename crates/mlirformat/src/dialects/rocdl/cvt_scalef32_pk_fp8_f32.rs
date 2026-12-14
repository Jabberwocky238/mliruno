use super::*;

/// Scaled convert two f32 to two fp8, updating packed vector
#[mlir::op(
    "rocdl.cvt.scalef32.pk.fp8.f32",
    format = "attr-dict $src0 `,` $src1 `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<2, I16>(old_vdst), F32(src0), F32(src1), F32(scale), FixedVectorOfLengthAndType<2, I16>(res), I1Attr(dst_lo_hi_sel))
)]
pub struct CvtScaleF32PkFp8F32Op {
    #[name = "oldVdst"]
    #[dtype(is = "vector<2xi16>")]
    pub old_vdst: ValueId,
    #[dtype(is = f32)]
    pub src0: ValueId,
    #[dtype(is = f32)]
    pub src1: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "dstLoHiSel"]
    #[attr(int = "i1")]
    pub dst_lo_hi_sel: Attribute<'static>,
    pub res: Type<'static>,
}
