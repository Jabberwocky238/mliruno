use super::*;

/// Convert a pair of float inputs to f8x2
#[mlir::op(
    "nvvm.convert.f32x2.to.f8x2",
    format = "$a `,` $b attr-dict `:` type($dst) `(` $dstTy `)`",
    traits(BoolAttr(relu), F32(a, b), AnyTypeOf<(I16, VectorOfLengthAndType<2, I8>)>(dst), ConvertF32x2ToF8x2(rnd, sat, relu, dst_ty))
)]
pub struct ConvertF32x2ToF8x2Op {
    #[dtype(is = f32)]
    pub a: ValueId,
    #[dtype(is = f32)]
    pub b: ValueId,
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
