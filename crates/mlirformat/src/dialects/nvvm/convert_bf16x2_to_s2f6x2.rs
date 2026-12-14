use super::*;

/// Convert a pair of BF16 inputs to S2F6x2
#[mlir::op(
    "nvvm.convert.bf16x2.to.s2f6x2",
    format = "$src (`,` $scaleFactor^)? attr-dict `:` type($src) `->` type($dst)",
    traits(BoolAttr(relu), VectorOfLengthAndType<2, BF16>(src), I16(scale_factor), AnyTypeOf<(I16, VectorOfLengthAndType<2, I8>)>(dst))
)]
pub struct ConvertBF16x2ToS2F6x2Op {
    pub src: ValueId,
    #[name = "scaleFactor"]
    #[dtype(is = i16)]
    pub scale_factor: Option<ValueId>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    pub dst: Type<'static>,
}
