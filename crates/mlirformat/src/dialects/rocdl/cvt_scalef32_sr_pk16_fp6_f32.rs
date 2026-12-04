#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.sr.pk16.fp6.f32`: Scale and convert packed f32 to packed fp6 with stochastic rounding
///
/// Convert 8 packed f32 values to packed fp6, multiplying by the exponent part of `scale`
/// before doing so and apply stochastic rounding. This op is for gfx1250+ arch.
#[mlir::op("rocdl.cvt.scalef32.sr.pk16.fp6.f32", format = "attr-dict $src `,` $seed `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Integer, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32SrPk16Fp6F32Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(seed_ty)]
    pub seed: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<16xf32>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub seed_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<3xi32>")]
    pub res: Type<'a>,
}
