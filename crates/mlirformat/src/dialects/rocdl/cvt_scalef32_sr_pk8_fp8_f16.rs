#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.sr.pk8.fp8.f16`: Scale and convert packed f16 to packed fp8 with stochastic rounding
///
/// Convert 8 packed f16 values to packed fp8, multiplying by the exponent part of `scale`
/// before doing so and apply stochastic rounding. This op is for gfx1250+ arch.
#[mlir::op("rocdl.cvt.scalef32.sr.pk8.fp8.f16", format = "attr-dict $src `,` $seed `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Integer, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32SrPk8Fp8F16Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(seed_ty)]
    pub seed: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<8xf16>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub seed_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xi32>")]
    pub res: Type<'a>,
}
