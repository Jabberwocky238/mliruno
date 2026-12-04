#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Sparse matrix fused multiply-accumulate (SMFMAC) intrinsic with 2:4
/// structured sparsity. The `index` operand provides the sparsity metadata,
/// and `cbsz`/`abid` control broadcast modes.
///
/// Example:
/// ```mlir
/// // SMFMAC with f16 inputs.
/// %r0 = rocdl.smfmac.f32.16x16x32.f16 %a0, %b0, %c0, %idx, 0, 0 :
///   (vector<4xf16>, vector<8xf16>, vector<4xf32>, i32) -> vector<4xf32>
///
/// // SMFMAC with bf16 inputs.
/// %r1 = rocdl.smfmac.f32.16x16x32.bf16 %a1, %b1, %c0, %idx, 0, 0 :
///   (vector<4xi16>, vector<8xi16>, vector<4xf32>, i32) -> vector<4xf32>
///
/// // SMFMAC with i8 inputs and i32 accumulator.
/// %r2 = rocdl.smfmac.i32.16x16x64.i8 %a2, %b2, %c2, %idx, 0, 0 :
///   (vector<2xi32>, vector<4xi32>, vector<4xi32>, i32) -> vector<4xi32>
///
/// // SMFMAC with fp8 inputs.
/// %r3 = rocdl.smfmac.f32.16x16x64.fp8.fp8 %a2, %b2, %c0, %idx, 0, 0 :
///   (vector<2xi32>, vector<4xi32>, vector<4xf32>, i32) -> vector<4xf32>
/// ```
#[mlir::op("rocdl.smfmac.f32.32x32x64.fp8.bf8", format = "$a `,` $b `,` $c `,` $index `,` $cbsz `,` $abid attr-dict `:` functional-type($a $b $c $index, $res)", results(res), ods("cbsz" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }, "abid" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector, K::Vector, K::Integer], results = [K::Vector]))]
pub struct smfmac_f32_32x32x64_fp8_bf8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[attr(int = "i32")]
    pub cbsz: Attribute<'a>,
    #[attr(int = "i32")]
    pub abid: Attribute<'a>,
    #[dtype(is = "vector<4xi32>")]
    pub a_ty: Type<'a>,
    #[dtype(is = "vector<8xi32>")]
    pub b_ty: Type<'a>,
    #[dtype(is = "vector<16xf32>")]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    #[dtype(is = "vector<16xf32>")]
    pub res: Type<'a>,
}
