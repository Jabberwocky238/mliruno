use super::*;

/// Convert a pair of f8 inputs to f16x2
#[mlir::op(
    "nvvm.convert.f8x2.to.f16x2",
    format = "$src attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)",
    traits(BoolAttr(relu), VectorOfLengthAndType<2, I8>(src), VectorOfLengthAndType<2, F16>(dst))
)]
pub struct ConvertF8x2ToF16x2Op {
    pub src: ValueId,
    #[name = "srcType"]
    #[attr]
    pub src_type: Type<'static>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    pub dst: Type<'static>,
}
