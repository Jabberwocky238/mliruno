#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.swmmac.bf16f32.16x16x64.bf16", format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type($a $b $c $index, $res)", results(res), ods("signA" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "signB" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "reuseA" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }, "reuseB" = C::Int { width: 1, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Any, K::Any, K::Any, K::Integer]))]
pub struct swmmac_bf16f32_16x16x64_bf16<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    #[attr(name = "signA", int = "i1", default = "0")]
    pub sign_a: Option<Attribute<'a>>,
    #[attr(name = "signB", int = "i1", default = "0")]
    pub sign_b: Option<Attribute<'a>>,
    #[attr(name = "reuseA", int = "i1", default = "0")]
    pub reuse_a: Option<Attribute<'a>>,
    #[attr(name = "reuseB", int = "i1", default = "0")]
    pub reuse_b: Option<Attribute<'a>>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub res: Type<'a>,
}
