use super::*;

/// Scale and convert two f32 to packed fp4 with stochiastic rounding, updating tied vector
#[mlir::op(
    "rocdl.cvt.scalef32.sr.pk.fp4.f32",
    format = "attr-dict $src `,` $seed `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(old_vdst), FixedVectorOfLengthAndType<2, F32>(src), I32(seed), F32(scale), I32(res), I32Attr(dst_sel_index))
)]
pub struct CvtScaleF32SrPkFp4F32Op {
    #[name = "oldVdst"]
    #[dtype(is = i32)]
    pub old_vdst: ValueId,
    #[dtype(is = "vector<2xf32>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub seed: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "dstSelIndex"]
    #[attr(int = "i32")]
    pub dst_sel_index: Attribute<'static>,
    pub res: Type<'static>,
}
