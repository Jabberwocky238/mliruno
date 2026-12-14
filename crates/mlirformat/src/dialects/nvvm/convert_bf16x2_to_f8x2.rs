use super::*;

/// Convert a pair of bf16 inputs to f8x2
#[mlir::op(
    "nvvm.convert.bf16x2.to.f8x2",
    format = "$src attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
    traits(BoolAttr(relu), VectorOfLengthAndType<2, BF16>(src), AnyTypeOf<(I16, VectorOfLengthAndType<2, I8>)>(dst), ConvertBf16x2ToF8x2(rnd, sat, relu, dst_ty))
)]
pub struct ConvertBF16x2ToF8x2Op {
    pub src: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rnd: Option<Attribute<'static>>,
    #[attr(dialect = "nvvm.sat_mode", default = "<NONE>")]
    pub sat: Option<Attribute<'static>>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[name = "dstTy"]
    #[attr]
    pub dst_ty: Type<'static>,
    pub dst: Type<'static>,
}
