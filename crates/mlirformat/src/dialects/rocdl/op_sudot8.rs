#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Mixed-signedness packed dot-product with per-operand sign controls.
/// Computes `res = sum_i a[i]*b[i] + c`. Each lane of `a` is treated as
/// signed when `signA = true`; when `signA = false`, the unsigned lane
/// value is zero-extended into a wider signed integer. `signB` controls
/// the same for `b`. `clamp` controls result clamping.
///
/// These ops correspond to RDNA's unified mixed-sign `v_dot4_i32_iu8`
/// and `v_dot8_i32_iu4` instructions (gfx11+).
///
/// Example:
/// ```mlir
/// %r = rocdl.sudot8 %a, %b, %c
///        {signA = true, signB = false, clamp = true} :
///      (i32, i32, i32) -> i32
/// ```
#[mlir::op("rocdl.sudot8", format = "$a `,` $b `,` $c attr-dict `:` functional-type($a $b $c, $res)", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("signA" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "signB" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "clamp" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Integer, K::Integer], results = [K::Integer]))]
pub struct sudot8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(name = "signA", int = "i1", default = "0")]
    pub sign_a: Option<Attribute<'a>>,
    #[attr(name = "signB", int = "i1", default = "0")]
    pub sign_b: Option<Attribute<'a>>,
    #[attr(int = "i1", default = "0")]
    pub clamp: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub b_ty: Type<'a>,
    #[dtype(is = i32)]
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}
