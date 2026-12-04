#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Matrix fused multiply-add (MFMA) intrinsic. Computes `D = A * B + C`
/// with matrix operands. The `cbsz`, `abid`, and `blgp` attributes control
/// broadcast and block layout modes.
///
/// Example:
/// ```mlir
/// %r0 = mfma.f32.32x32x4bf16.1k %a0, %b0, %c0, 0, 0, none : (vector<4xi16>, vector<4xi16>, vector<32xf32>) -> vector<32xf32>
/// ```
#[mlir::op("rocdl.mfma.f32.32x32x4bf16.1k", format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type($a $b $c, $res)", results(res), ods("cbsz" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "abid" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "blgp" = C::Dialect("rocdl.mfma_perm_b")), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct mfma_f32_32x32x4bf16_1k<'a> {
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
    #[attr(dialect = "rocdl<mfma_perm_b")]
    pub blgp: Attribute<'a>,
    #[dtype(is = "vector<4xi16>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<4xi16>")]
    pub b_ty: Type<'a>,
    #[dtype(is = "vector<32xf32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = "vector<32xf32>")]
    pub res: Type<'a>,
}
