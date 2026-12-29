use super::*;

use mlircontext::Attr;

/// Scaled convert bf16to bf8 with stochiastic rounding, updating packed vector
#[mlir::op(
    "rocdl.cvt.scalef32.sr.bf8.bf16",
    format = "attr-dict $src0 `,` $seed `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
    traits(Pure, I32(old_vdst), BF16(src0), I32(seed), F32(scale), I32(res), I32Attr(dst_sel_index))
)]
pub struct CvtScaleF32SrBf8BF16Op {
    #[name = "oldVdst"]
    #[dtype(is = i32)]
    pub old_vdst: ValueId,
    #[dtype(is = bf16)]
    pub src0: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "dstSelIndex"]
    #[attr(int = "i32")]
    pub dst_sel_index: Attr,
    pub res: Ty,
}
