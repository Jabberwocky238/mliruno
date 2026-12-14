use super::*;

/// Scales 16 bf6 and converts them to 16 f32.
#[mlir::op(
    "rocdl.cvt.scale.pk16.f32.bf6",
    format = "attr-dict $src `,` $scale `[` $scaleSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<3, I32>(src), I32(scale), FixedVectorOfLengthAndType<16, F32>(res), I32Attr(scale_sel))
)]
pub struct CvtPkScalePk16F32Bf6Op {
    #[dtype(is = "vector<3xi32>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub scale: ValueId,
    #[name = "scaleSel"]
    #[attr(int = "i32")]
    pub scale_sel: Attribute<'static>,
    pub res: Type<'static>,
}
