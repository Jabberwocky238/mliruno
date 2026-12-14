use super::*;

/// Convert vector<4xf32> to packed f6x4 with stochastic rounding (.rs) and satfinite
#[mlir::op(
    "nvvm.convert.f32x4.to.f6x4",
    format = "$src `,` $rbits attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
    traits(BoolAttr(relu), VectorOfLengthAndType<4, F32>(src), I32(rbits), VectorOfLengthAndType<4, I8>(dst), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ConvertF32x4ToF6x4(dst_ty))
)]
pub struct ConvertF32x4ToF6x4Op {
    pub src: ValueId,
    #[dtype(is = i32)]
    pub rbits: ValueId,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    #[name = "dstTy"]
    #[attr]
    pub dst_ty: Type<'static>,
    pub dst: Type<'static>,
}
