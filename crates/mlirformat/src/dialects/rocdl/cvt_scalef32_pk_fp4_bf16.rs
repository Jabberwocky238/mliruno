use super::*;

/// Scale and convert two bf16 to packed fp4, updating tied vector
#[mlir::op(
    "rocdl.cvt.scalef32.pk.fp4.bf16",
    format = "attr-dict $src `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(old_vdst), FixedVectorOfLengthAndType<2, BF16>(src), F32(scale), I32(res), I32Attr(dst_sel_index))
)]
pub struct CvtScaleF32PkFp4Bf16Op {
    #[name = "oldVdst"]
    #[dtype(is = i32)]
    pub old_vdst: ValueId,
    #[dtype(is = "vector<2xbf16>")]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "dstSelIndex"]
    #[attr(int = "i32")]
    pub dst_sel_index: Attribute<'static>,
    pub res: Type<'static>,
}
