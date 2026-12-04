#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wave Matrix Multiply-Accumulate (WMMA) intrinsic.
///
/// Example:
/// ```mlir
/// // WMMA with f16 inputs and f32 accumulator.
/// %r = rocdl.wmma.f32.16x16x16.f16 %a, %b, %c :
///   (vector<16xf16>, vector<16xf16>, vector<8xf32>) -> vector<8xf32>
/// ```
#[mlir::op("rocdl.wmma.f32.16x16x16.bf8_fp8", format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)", results(res))]
pub struct wmma_f32_16x16x16_bf8_fp8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    pub res: Type<'a>,
}
