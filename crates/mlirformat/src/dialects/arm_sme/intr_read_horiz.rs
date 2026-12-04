#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.read.horiz", results(res), ods("tile_id" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector, K::Integer]))]
pub struct aarch64_sme_read_horiz<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[slot(tile_slice_index_ty)]
    pub tile_slice_index: ValueId,
    #[attr(int = "i32")]
    pub tile_id: Attribute<'a>,
    pub vector_ty: Type<'a>,
    pub predicate_ty: Type<'a>,
    #[dtype(is = i32)]
    pub tile_slice_index_ty: Type<'a>,
    pub res: Type<'a>,
}
