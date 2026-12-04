#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wave Matrix Multiply-Accumulate (WMMA) with output operand selection.
///
/// Example:
/// ```mlir
/// // WMMA f16 with opsel control.
/// %r = rocdl.wmma.f16.16x16x16.f16 %a, %b, %c {opsel = false} :
///   (vector<16xf16>, vector<16xf16>, vector<16xf16>) -> vector<16xf16>
/// ```
#[mlir::op("rocdl.wmma.bf16.16x16x16.bf16", format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)", results(res), ods("opsel" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct wmma_bf16_16x16x16_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(int = "i1", default = "0")]
    pub opsel: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    pub res: Type<'a>,
}
