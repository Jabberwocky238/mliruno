#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.st1q.horiz", effects(write(operand = 1)), ods("tile_id" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Any, K::Integer]))]
pub struct aarch64_sme_st1q_horiz<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[slot(store_address_ty)]
    pub store_address: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(int = "i32")]
    pub tile_id: Attribute<'a>,
    pub predicate_ty: Type<'a>,
    pub store_address_ty: Type<'a>,
    #[dtype(is = i32)]
    pub tile_slice_index_ty: Type<'a>,
}
