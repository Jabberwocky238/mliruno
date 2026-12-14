use super::*;

/// Scaled convert two bf16to two fp8, updating packed vector
#[mlir::op(
    "rocdl.cvt.scalef32.pk.fp8.bf16",
    format = "attr-dict $src0 `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<2, I16>(old_vdst), FixedVectorOfLengthAndType<2, BF16>(src0), F32(scale), FixedVectorOfLengthAndType<2, I16>(res), I1Attr(dst_lo_hi_sel))
)]
pub struct CvtScaleF32PkFp8Bf16Op {
    #[name = "oldVdst"]
    #[dtype(is = "vector<2xi16>")]
    pub old_vdst: ValueId,
    #[dtype(is = "vector<2xbf16>")]
    pub src0: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "dstLoHiSel"]
    #[attr(int = "i1")]
    pub dst_lo_hi_sel: Attribute<'static>,
    pub res: Type<'static>,
}
