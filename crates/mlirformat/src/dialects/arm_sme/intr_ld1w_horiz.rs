#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.ld1w.horiz", ods("tile_id" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Any, K::Integer]))]
pub struct aarch64_sme_ld1w_horiz<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[slot(load_address_ty)]
    pub load_address: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(int = "i32")]
    pub tile_id: Attribute<'a>,
    pub predicate_ty: Type<'a>,
    pub load_address_ty: Type<'a>,
    #[dtype(is = i32)]
    pub tile_slice_index_ty: Type<'a>,
}
