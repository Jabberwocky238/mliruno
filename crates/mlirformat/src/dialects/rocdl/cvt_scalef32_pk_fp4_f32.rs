use super::*;

/// Scale and convert two f32 values to two packed fp4, updating tied vector
#[mlir::op(
    "rocdl.cvt.scalef32.pk.fp4.f32",
    format = "attr-dict $src0 `,` $src1 `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(old_vdst), F32(src0), F32(src1), F32(scale), I32(res), I32Attr(dst_sel_index))
)]
pub struct CvtScaleF32PkFp4F32Op {
    #[name = "oldVdst"]
    #[dtype(is = i32)]
    pub old_vdst: ValueId,
    #[dtype(is = f32)]
    pub src0: ValueId,
    #[dtype(is = f32)]
    pub src1: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "dstSelIndex"]
    #[attr(int = "i32")]
    pub dst_sel_index: Attribute<'static>,
    pub res: Type<'static>,
}
