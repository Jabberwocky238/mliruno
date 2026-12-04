#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.pk.bf8.f32`: Scaled convert two f32 to two bf8, updating packed vector
///
/// Convert two f32 values in `src0` and `src1` to two bf8 bytes,
/// dividing by the exponent in `scale`. The bytes are packed into
/// a 16-bit value which is inserted into `oldVdst` at the `dstLoHiSel`
/// position, with the entire updated vector being returned.
#[mlir::op("rocdl.cvt.scalef32.pk.bf8.f32", format = "attr-dict $src0 `,` $src1 `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dstLoHiSel" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Float, K::Float, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32PkBf8F32Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstLoHiSel", int = "i1")]
    pub dst_lo_hi_sel: Attribute<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src0_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src1_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xi16>")]
    pub res: Type<'a>,
}
