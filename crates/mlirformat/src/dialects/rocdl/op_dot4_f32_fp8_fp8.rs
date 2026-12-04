#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Packed intra-lane dot-product with no clamp control.
/// Computes `res = sum_i a[i]*b[i] + c`. Covers the full-f16/bf16
/// accumulator forms (`fdot2.f16.f16`, `fdot2.bf16.bf16`) and the
/// FP8/BF8 `dot4.f32.*` variants, whose hardware instructions have no
/// CLAMP bit in their modifier word.
///
/// Example:
/// ```mlir
/// %r = rocdl.dot4.f32.fp8.fp8 %a, %b, %c : (i32, i32, f32) -> f32
/// ```
#[mlir::op("rocdl.dot4.f32.fp8.fp8", format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct dot4_f32_fp8_fp8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[dtype(is = i32)]
    pub a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub b_ty: Type<'a>,
    #[dtype(is = f32)]
    pub c_ty: Type<'a>,
    #[dtype(is = f32)]
    pub res: Type<'a>,
}
