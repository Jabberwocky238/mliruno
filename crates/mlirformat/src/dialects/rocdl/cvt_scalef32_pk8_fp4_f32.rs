#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk8.fp4.f32`: Scale and convert packed f32 to packed fp4
///
/// Convert 8 packed f32 values to packed fp4, multiplying by the exponent part of `scale`
/// before doing so. This op is for gfx1250+ arch.
#[mlir::op("rocdl.cvt.scalef32.pk8.fp4.f32", format = "attr-dict $src `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Float], results = [K::Integer]))]
pub struct CvtScaleF32Pk8Fp4F32Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<8xf32>")]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
