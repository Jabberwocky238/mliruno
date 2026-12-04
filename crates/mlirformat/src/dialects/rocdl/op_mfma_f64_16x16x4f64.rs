#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Double-precision matrix fused multiply-add (MFMA) intrinsic. On gfx94x,
/// the `blgp` immarg is a NEG bitfield rather than a B-lane permutation.
///
/// Example:
/// ```mlir
/// %r0 = mfma.f64.16x16x4f64 %a0, %b0, %c0, 0, 0, neg_a|neg_b : (f64, f64, vector<4xf64>) -> vector<4xf64>
/// ```
#[mlir::op("rocdl.mfma.f64.16x16x4f64", format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type($a $b $c, $res)", results(res), ods("cbsz" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "abid" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "blgp" = C::Dialect("rocdl.mfma_neg_modifier")), kinds(operands = [K::Any, K::Any, K::Vector], results = [K::Vector]))]
pub struct mfma_f64_16x16x4f64<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attribute<'a>,
    #[attr(int = "i32")]
    pub abid: Attribute<'a>,
    #[attr(dialect = "rocdl<mfma_neg_modifier")]
    pub blgp: Attribute<'a>,
    #[dtype(is = f64)]
    pub a_ty: Type<'a>,
    #[dtype(is = f64)]
    pub b_ty: Type<'a>,
    #[dtype(is = "vector<4xf64>")]
    pub c_ty: Type<'a>,
    #[dtype(is = "vector<4xf64>")]
    pub res: Type<'a>,
}
