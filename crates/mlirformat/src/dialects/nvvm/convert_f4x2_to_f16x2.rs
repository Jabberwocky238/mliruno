use super::*;

/// Convert a pair of f4 inputs to f16x2
#[mlir::op(
    "nvvm.convert.f4x2.to.f16x2",
    format = "$src attr-dict `:` type($src) `(` $srcType `)` `->` type($dst)",
    traits(BoolAttr(relu), I8(src), VectorOfLengthAndType<2, F16>(dst))
)]
pub struct ConvertF4x2ToF16x2Op {
    pub src: ValueId,
    #[name = "srcType"]
    #[attr]
    pub src_type: Type<'static>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    pub dst: Type<'static>,
}
