use super::*;

use mlircontext::Attr;

/// Scaled convert two fp8to two bf16
#[mlir::op(
    "rocdl.cvt.scalef32.pk.bf16.fp8",
    format = "attr-dict $src `[` $srcLoHiSel `]` `,` $scale `:` type($res)",
    traits(Pure, I32(src), F32(scale), FixedVectorOfLengthAndType<2, BF16>(res), I1Attr(src_lo_hi_sel))
)]
pub struct CvtScaleF32PkBf16Fp8Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "srcLoHiSel"]
    #[attr(int = "i1")]
    pub src_lo_hi_sel: Attr,
    pub res: Ty,
}
