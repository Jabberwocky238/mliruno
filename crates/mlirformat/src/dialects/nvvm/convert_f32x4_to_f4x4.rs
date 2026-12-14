use super::*;

/// Convert vector<4xf32> to packed f4x4 with stochastic rounding (.rs) and satfinite
#[mlir::op(
    "nvvm.convert.f32x4.to.f4x4",
    format = "$src `,` $rbits attr-dict `:` type($src) `->` type($dst) `(` $dstTy `)`",
    traits(BoolAttr(relu), VectorOfLengthAndType<4, F32>(src), I32(rbits), I16(dst), AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, ConvertF32x4ToF4x4(dst_ty))
)]
pub struct ConvertF32x4ToF4x4Op {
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
