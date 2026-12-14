use super::*;

/// Scaled convert fp8 from packed vector to f32
#[mlir::op(
    "rocdl.cvt.scalef32.f32.fp8",
    format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, I32(src), F32(scale), F32(res), I32Attr(src_sel_index))
)]
pub struct CvtScaleF32F32Fp8Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[dtype(is = f32)]
    pub scale: ValueId,
    #[name = "srcSelIndex"]
    #[attr(int = "i32")]
    pub src_sel_index: Attribute<'static>,
    pub res: Type<'static>,
}
