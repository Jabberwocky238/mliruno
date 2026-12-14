use super::*;

/// Scales 8 fp8 and converts them to 8 bf16.
#[mlir::op(
    "rocdl.cvt.scale.pk8.bf16.fp8",
    format = "attr-dict $src `,` $scale `[` $scaleSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, FixedVectorOfLengthAndType<2, I32>(src), I32(scale), FixedVectorOfLengthAndType<8, BF16>(res), I32Attr(scale_sel))
)]
pub struct CvtPkScalePk8Bf16Fp8Op {
    #[dtype(is = "vector<2xi32>")]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub scale: ValueId,
    #[name = "scaleSel"]
    #[attr(int = "i32")]
    pub scale_sel: Attribute<'static>,
    pub res: Type<'static>,
}
