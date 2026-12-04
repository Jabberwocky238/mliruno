#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk.bf16.bf8`: Scaled convert two bf8to two bf16
///
/// Convert two packed bf8 values in `src0` to two bf16 values, multiplying by the exponent in `scale`.
/// The two values to be converted are selected from the low or high half
/// of `src` (a packed vector represented as an `i32`)
/// on the basis of `srcLoHiSel`.
#[mlir::op("rocdl.cvt.scalef32.pk.bf16.bf8", format = "attr-dict $src `[` $srcLoHiSel `]` `,` $scale `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("srcLoHiSel" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32PkBf16Bf8Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "srcLoHiSel", int = "i1")]
    pub src_lo_hi_sel: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xbf16>")]
    pub res: Type<'a>,
}
