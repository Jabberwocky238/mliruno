#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scalef32.sr.pk.fp4.bf16`: Scale and convert two bf16 to packed fp4 with stochiastic rounding, updating tied vector
///
/// Convert two packed bf16 values to packed
/// fp4, dividing by the exponent part of `scale`
/// before doing so and using `seed` as the random seed for
/// stochiastic rounding.
///
/// The two scaled values are packed (little-endian)
/// into a byte. That byte is used to update the `dstSelIndex`th
/// byte of `oldVdst`, which is returned in its entirity.
#[mlir::op("rocdl.cvt.scalef32.sr.pk.fp4.bf16", format = "attr-dict $src `,` $seed `,` $scale `->` $oldVdst `[` $dstSelIndex `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dstSelIndex" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Vector, K::Integer, K::Float], results = [K::Integer]))]
pub struct CvtScaleF32SrPkFp4Bf16Op<'a> {
    #[slot(old_vdst_ty, name = "oldVdst")]
    pub old_vdst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(seed_ty)]
    pub seed: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "dstSelIndex", int = "i32")]
    pub dst_sel_index: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_vdst_ty: Type<'a>,
    #[dtype(is = "vector<2xbf16>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub seed_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
