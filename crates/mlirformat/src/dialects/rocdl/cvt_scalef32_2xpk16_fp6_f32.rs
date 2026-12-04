#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.2xpk16.fp6.f32`: Scale and convert two vector<16xf32> to 32 packed fp6
///
/// Convert 32 single-precision float values, packed into two length-16
/// vectors that will be logically concanenated, to packed fp6, dividing by the exponent part of `scale`
/// before doing so.
#[mlir::op("rocdl.cvt.scalef32.2xpk16.fp6.f32", format = "attr-dict $src0 `,` $src1 `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector, K::Vector, K::Float], results = [K::Vector]))]
pub struct CvtScaleF322xPk16Fp6F32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[dtype(is = "vector<16xf32>")]
    pub src0_ty: Type<'a>,
    #[dtype(is = "vector<16xf32>")]
    pub src1_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<6xi32>")]
    pub res: Type<'a>,
}
