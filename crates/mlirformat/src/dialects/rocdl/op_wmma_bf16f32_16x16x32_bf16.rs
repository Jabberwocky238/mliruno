#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Wave Matrix Multiply-Accumulate (WMMA) with different C and D types.
///
/// Example:
/// ```mlir
/// // WMMA bf16 output from f32 accumulator with bf16 inputs.
/// %r = rocdl.wmma.bf16f32.16x16x32.bf16 %a, %b, %c, modC = none :
///   (vector<16xbf16>, vector<16xbf16>, vector<8xf32>) -> vector<16xbf16>
/// ```
#[mlir::op("rocdl.wmma.bf16f32.16x16x32.bf16", format = "$a `,` $b `,` $c `,` `modC` `=` $modC attr-dict `:` functional-type($a $b $c, $res)", results(res), ods("modC" = C::Dialect("rocdl.wmma_c_modifier"), "reuseA" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "reuseB" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }))]
pub struct wmma_bf16f32_16x16x32_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[attr(name = "modC", dialect = "rocdl<wmma_c_modifier", default = "none")]
    pub mod_c: Option<Attribute<'a>>,
    #[attr(name = "reuseA", int = "i1", default = "0")]
    pub reuse_a: Option<Attribute<'a>>,
    #[attr(name = "reuseB", int = "i1", default = "0")]
    pub reuse_b: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    pub res: Type<'a>,
}
