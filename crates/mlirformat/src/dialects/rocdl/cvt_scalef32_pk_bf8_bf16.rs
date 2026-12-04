#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk.bf8.bf16`: Scaled convert two bf16to two bf8, updating packed vector
///
/// Convert two bf16 values in `src0` to two bf8 bytes, dividing by the exponent in `scale`. The bytes are
/// packed into a 16-bit value which is inserted into `oldVdst` at the
/// `dstLoHiSel` position, with the entire updated vector being returned.
#[mlir::op("rocdl.cvt.scalef32.pk.bf8.bf16", format = "attr-dict $src0 `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dstLoHiSel" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32PkBf8Bf16Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstLoHiSel", int = "i1")]
    pub dst_lo_hi_sel: Attribute<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = "vector<2xbf16>")]
    pub src0_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub res: Type<'a>,
}
