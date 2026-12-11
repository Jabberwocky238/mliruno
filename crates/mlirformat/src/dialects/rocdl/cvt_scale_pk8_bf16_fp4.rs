use super::*;

/// Scales 8 fp4 and converts them to 8 bf16.
#[mlir::op(
    "rocdl.cvt.scale.pk8.bf16.fp4",
    format = "attr-dict $src `,` $scale `[` $scaleSel `]` `:` type($res)",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect)
)]
pub struct CvtPkScalePk8Bf16Fp4Op {
    #[dtype(is = i32)]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub scale: ValueId,
    #[name = "scaleSel"]
    #[attr(int = "i32")]
    pub scale_sel: Attribute<'static>,
    pub res: Type<'static>,
}
