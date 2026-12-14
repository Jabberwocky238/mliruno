use super::*;

/// Scaled convert bf16to fp8 with stochiastic rounding, updating packed vector
#[mlir::op(
    "rocdl.cvt.scalef32.sr.fp8.bf16",
    format = "attr-dict $src0 `,` $seed `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(old_vdst), BF16(src0), I32(seed), F32(scale), I32(res), I32Attr(dst_sel_index))
)]
pub struct CvtScaleF32SrFp8BF16Op {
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
    pub dst_sel_index: Attribute<'static>,
    pub res: Type<'static>,
}
