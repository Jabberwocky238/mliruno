use super::*;

/// Scale and convert two packed fp4 to packed f32
#[mlir::op(
    "rocdl.cvt.scalef32.pk.f32.fp4",
    format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(src), F32(scale), FixedVectorOfLengthAndType<2, F32>(res), I32Attr(src_sel_index))
)]
pub struct CvtScaleF32PkF32Fp4Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "srcSelIndex"]
    #[attr(int = "i32")]
    pub src_sel_index: Attribute<'static>,
    pub res: Type<'static>,
}
