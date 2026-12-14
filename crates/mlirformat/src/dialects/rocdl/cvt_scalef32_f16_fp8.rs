use super::*;

/// Scaled convert fp8 from packed vector to f16, updating tied result
#[mlir::op(
    "rocdl.cvt.scalef32.f16.fp8",
    format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<2, F16>(old_vdst), I32(src), F32(scale), FixedVectorOfLengthAndType<2, F16>(res), I32Attr(src_sel_index), I1Attr(dst_lo_hi_sel))
)]
pub struct CvtScaleF32F16Fp8Op {
    #[name = "oldVdst"]
    #[dtype(is = "vector<2xf16>")]
    pub old_vdst: ValueId,
    #[dtype(is = i32)]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "srcSelIndex"]
    #[attr(int = "i32")]
    pub src_sel_index: Attribute<'static>,
    #[name = "dstLoHiSel"]
    #[attr(int = "i1")]
    pub dst_lo_hi_sel: Attribute<'static>,
    pub res: Type<'static>,
}
