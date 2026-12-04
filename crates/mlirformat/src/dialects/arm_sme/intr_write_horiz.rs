#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.write.horiz", ods("tile_id" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Integer, K::Vector, K::Vector]))]
pub struct aarch64_sme_write_horiz<'a> {
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[attr(int = "i32")]
    pub tile_id: Attribute<'a>,
    #[dtype(is = i32)]
    pub tile_slice_index_ty: Type<'a>,
    pub predicate_ty: Type<'a>,
    pub vector_ty: Type<'a>,
}
