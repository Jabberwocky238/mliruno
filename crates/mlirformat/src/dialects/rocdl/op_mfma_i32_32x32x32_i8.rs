#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Matrix fused multiply-add (MFMA) intrinsic. Computes `D = A * B + C`
/// with matrix operands. The `cbsz`, `abid`, and `blgp` attributes control
/// broadcast and block layout modes.
///
/// Example:
/// ```mlir
/// %r0 = mfma.i32.32x32x32.i8 %a0, %b0, %c0, 0, 0, none : (vector<4xi32>, vector<4xi32>, vector<16xi32>) -> vector<16xi32>
/// ```
#[mlir::op("rocdl.mfma.i32.32x32x32.i8", format = "$a `,` $b `,` $c `,` $cbsz `,` $abid `,` $blgp attr-dict `:` functional-type($a $b $c, $res)", results(res), ods("cbsz" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "abid" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "blgp" = C::Dialect("rocdl.mfma_perm_b")), kinds(operands = [K::Vector, K::Vector, K::Vector], results = [K::Vector]))]
pub struct mfma_i32_32x32x32_i8<'a> {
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
    #[dtype(is = "vector<4xi32>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub b_ty: Type<'a>,
    #[dtype(is = "vector<16xi32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = "vector<16xi32>")]
    pub res: Type<'a>,
}
