#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.f32.bf8`: Scaled convert bf8 from packed vector to f32
///
/// Convert a bf8 byte from `src`, selected by
/// `srcSelIndex`, to f32, multiplying it by the exponent of `scale`.
///
/// The bytes are stored in an `i32`, not a `<4 x i8>`.
#[mlir::op("rocdl.cvt.scalef32.f32.bf8", format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("srcSelIndex" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Float], results = [K::Float]))]
pub struct CvtScaleF32F32Bf8Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "srcSelIndex", int = "i32")]
    pub src_sel_index: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}
