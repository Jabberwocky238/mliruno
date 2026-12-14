use super::*;

/// Convert an f16x2 input to f8x2
#[mlir::op(
    "nvvm.convert.f16x2.to.f8x2",
    format = "$a attr-dict `:` type($a) `->` type($dst) `(` $dstTy `)`",
    traits(BoolAttr(relu), VectorOfLengthAndType<2, F16>(a), AnyTypeOf<(I16, VectorOfLengthAndType<2, I8>)>(dst), ConvertF16x2ToF8x2(dst_ty))
)]
pub struct ConvertF16x2ToF8x2Op {
    pub a: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[name = "dstTy"]
    #[attr]
    pub dst_ty: Type<'static>,
    pub dst: Type<'static>,
}
