#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.cvt.scale.pk16.bf16.bf6`: Scales 16 bf6 and converts them to 16 bf16.
///
/// Available on gfx1250+.
#[mlir::op("rocdl.cvt.scale.pk16.bf16.bf6", format = "attr-dict $src `,` $scale `[` $scaleSel `]` `:` type($res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("scaleSel" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Integer], results = [K::Vector]))]
pub struct CvtPkScalePk16Bf16Bf6Op<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(name = "scaleSel", int = "i32")]
    pub scale_sel: Attribute<'a>,
    #[dtype(is = "vector<3xi32>")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_ty: Type<'a>,
    #[dtype(is = "vector<16xbf16>")]
    pub res: Type<'a>,
}
