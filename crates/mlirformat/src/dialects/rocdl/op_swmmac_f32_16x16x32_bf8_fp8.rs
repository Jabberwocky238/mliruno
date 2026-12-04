#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("rocdl.swmmac.f32.16x16x32.bf8.fp8", format = "$a `,` $b `,` $c `,` $index attr-dict `:` functional-type($a $b $c $index, $res)", results(res), kinds(operands = [K::Any, K::Any, K::Any, K::Integer]))]
pub struct swmmac_f32_16x16x32_bf8_fp8<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(c_ty)]
    pub c: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub c_ty: Type<'a>,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub res: Type<'a>,
}
