#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.f16.bf8`: Scaled convert bf8 from packed vector to f16, updating tied result
///
/// Convert a bf8 byte from `src`, selected by
/// `srcSelIndex`, to f16 while multiplying it by the expontent of `scale`,
/// and place it into the `dstLoHiSel`th bit
/// of `oldVdst` preserving the other element of that vector in
/// the return value.
///
/// The bytes are stored as an `i32` and not a `<4 x i8>`.
#[mlir::op("rocdl.cvt.scalef32.f16.bf8", format = "attr-dict $src `[` $srcSelIndex `]` `,` $scale `->` $oldVdst `[` $dstLoHiSel `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("srcSelIndex" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "dstLoHiSel" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Integer, K::Float], results = [K::Vector]))]
pub struct CvtScaleF32F16Bf8Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "srcSelIndex", int = "i32")]
    pub src_sel_index: Attribute<'a>,
    #[attr(name = "dstLoHiSel", int = "i1")]
    pub dst_lo_hi_sel: Attribute<'a>,
    #[dtype(is = "vector<2xf16>")]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<2xf16>")]
    pub res: Type<'a>,
}
