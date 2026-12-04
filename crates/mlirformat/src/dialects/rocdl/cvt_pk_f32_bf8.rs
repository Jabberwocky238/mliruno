#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.pk.f32.bf8`: Convert packed bf8 to packed f32
///
/// Convert `src` based on $wordSel to packed fp32.
///
/// Example:
/// ```mlir
/// // Unpack bf8 word to packed f32.
/// %0 = rocdl.cvt.pk.f32.bf8 %src[false] : vector<2xf32>
/// ```
#[mlir::op("rocdl.cvt.pk.f32.bf8", format = "attr-dict $src `[` $wordSel `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("wordSel" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer]))]
pub struct CvtPkF32Bf8Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(name = "wordSel", int = "i1")]
    pub word_sel: Attribute<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    pub res: Type<'a>,
}
