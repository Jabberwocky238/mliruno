use super::*;

/// Convert s2f6x2 to bf16x2
#[mlir::op(
    "nvvm.convert.s2f6x2.to.bf16x2",
    format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `->` type($dst)",
    traits(BoolAttr(relu), VectorOfLengthAndType<2, I8>(src), I16(scale_factor), VectorOfLengthAndType<2, BF16>(dst))
)]
pub struct ConvertS2F6x2ToBF16x2Op {
    pub src: ValueId,
    #[name = "scaleFactor"]
    #[dtype(is = i16)]
    pub scale_factor: Option<ValueId>,
    #[attr(dialect = "nvvm.sat_mode", default = "<NONE>")]
    pub sat: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    pub dst: Type<'static>,
}
