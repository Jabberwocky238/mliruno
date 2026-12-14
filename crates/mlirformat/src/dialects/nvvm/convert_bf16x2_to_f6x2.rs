use super::*;

/// Convert an bf16x2 input to f6x2
#[mlir::op(
    "nvvm.convert.bf16x2.to.f6x2",
    format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
    traits(BoolAttr(relu), VectorOfLengthAndType<2, BF16>(src), AnyTypeOf<(I16, VectorOfLengthAndType<2, I8>)>(dst))
)]
pub struct ConvertBF16x2ToF6x2Op {
    pub src: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[name = "dstTy"]
    #[attr]
    pub dst_ty: Type<'static>,
    pub dst: Type<'static>,
}
