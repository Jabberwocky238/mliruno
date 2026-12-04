#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.masked.scatter", format = "$value `,` $ptrs `,` $mask attr-dict `:` type($value) `,` type($mask) `into` type($ptrs)", ods("alignment" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector, K::Vector]))]
pub struct masked_scatter<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub ptrs_ty: Type<'a>,
    pub mask_ty: Type<'a>,
}
