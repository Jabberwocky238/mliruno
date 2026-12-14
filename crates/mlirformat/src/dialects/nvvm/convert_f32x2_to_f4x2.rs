use super::*;

/// Convert a pair of float inputs to f4x2
#[mlir::op(
    "nvvm.convert.f32x2.to.f4x2",
    format = "$a `,` $b attr-dict `:` type($dst) `(` $dstTy `)`",
    traits(BoolAttr(relu), F32(a, b), I8(dst), ConvertF32x2ToF4x2(dst_ty))
)]
pub struct ConvertF32x2ToF4x2Op {
    #[dtype(is = f32)]
    pub a: ValueId,
    #[dtype(is = f32)]
    pub b: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[name = "dstTy"]
    #[attr]
    pub dst_ty: Type<'static>,
    pub dst: Type<'static>,
}
