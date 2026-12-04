#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk.bf16.fp4`: Scale and convert two packed fp4 to packed bf16
///
/// Convert two packed fp4 (f4E2M1) values  stored as one byte of a 32-bit integer
/// to packed bf16, multiplying by the exponent part of `scale`
/// before doing so.
///
/// The byte to convert is chosen by `srcSelIndex`.
#[mlir::op("rocdl.cvt.scalef32.pk.bf16.fp4", format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("srcSelIndex" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32PkBf16Fp4Op<'a> {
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
    #[dtype(is = "vector<2xbf16>")]
    pub res: Type<'a>,
}
