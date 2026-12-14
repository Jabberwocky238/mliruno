use super::*;

/// Convert a pair of f32 inputs to S2F6x2
#[mlir::op(
    "nvvm.convert.f32x2.to.s2f6x2",
    format = "$a `,` $b (`,` $scaleFactor^)? attr-dict `:` type($dst)",
    traits(BoolAttr(relu), F32(a, b), I16(scale_factor), AnyTypeOf<(I16, VectorOfLengthAndType<2, I8>)>(dst))
)]
pub struct ConvertF32x2ToS2F6x2Op {
    #[dtype(is = f32)]
    pub a: ValueId,
    #[dtype(is = f32)]
    pub b: ValueId,
    #[name = "scaleFactor"]
    #[dtype(is = i16)]
    pub scale_factor: Option<ValueId>,
    #[attr(default = "false")]
    pub relu: Option<Attribute<'static>>,
    pub dst: Type<'static>,
}
