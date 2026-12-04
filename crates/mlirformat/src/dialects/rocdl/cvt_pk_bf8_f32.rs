#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.pk.bf8.f32`: Convert two f32's to bf8
///
/// Convert `srcA` and `srcB` to bf8 and store into the low/high word of
/// `old`, preserving the other word.
///
/// Example:
/// ```mlir
/// // Pack two f32 values into bf8 in the low word of old.
/// %0 = rocdl.cvt.pk.bf8.f32 %a, %b -> %old[false] : i32
/// ```
#[mlir::op("rocdl.cvt.pk.bf8.f32", format = "attr-dict $srcA `,` $srcB `->` $old `[` $wordSel `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("wordSel" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Float, K::Float, K::Integer]))]
pub struct CvtPkBf8F32Op<'a> {
    #[slot(src_a_ty, name = "srcA")]
    pub src_a: ValueId,
    #[slot(src_b_ty, name = "srcB")]
    pub src_b: ValueId,
    #[slot(old_ty)]
    pub old: ValueId,
    #[attr(name = "wordSel", int = "i1")]
    pub word_sel: Attribute<'a>,
    #[dtype(is = f32)]
    pub src_a_ty: Type<'a>,
    #[dtype(is = f32)]
    pub src_b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub old_ty: Type<'a>,
    pub res: Type<'a>,
}
