#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.sr.bf8.bf16`: Scaled convert bf16to bf8 with stochiastic rounding, updating packed vector
///
/// Convert a bf16 value in `src0` to a bf8 bytes, dividing by the exponent in `scale` and using `seed`
/// for stochiastic rounding. Place the resulting byte in the
/// `dstSelIndex`th bit of `oldVdst` and return the entire packed vector,
/// which is stored as an `i32`.
#[mlir::op("rocdl.cvt.scalef32.sr.bf8.bf16", format = "attr-dict $src0 `,` $seed `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dstSelIndex" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Any, K::Integer, K::Float], results = [K::Integer]))]
pub struct CvtScaleF32SrBf8BF16Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(seed_ty)]
    pub seed: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstSelIndex", int = "i32")]
    pub dst_sel_index: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = bf16)]
    pub src0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub seed_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
