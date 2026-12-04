#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk32.f16.fp6`: Scale and convert packed fp6 to packed f16
///
/// Convert 32 packed fp6 values to packed f16, multiplying by the exponent part of `scale`
/// before doing so.
#[mlir::op("rocdl.cvt.scalef32.pk32.f16.fp6", format = "attr-dict $src `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32Pk32F16Fp6Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<6xi32>")]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<32xf16>")]
    pub res: Type<'a>,
}
