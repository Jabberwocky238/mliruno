#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.usmopa.wide", ods("tile_id" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(operands = [K::Vector, K::Vector, K::Vector, K::Vector]))]
pub struct aarch64_sme_usmopa_wide<'a> {
    #[slot(lhs_predicate_ty)]
    pub lhs_predicate: ValueId,
    #[slot(rhs_predicate_ty)]
    pub rhs_predicate: ValueId,
    #[slot(lhs_vector_ty)]
    pub lhs_vector: ValueId,
    #[slot(rhs_vector_ty)]
    pub rhs_vector: ValueId,
    #[attr(int = "i32")]
    pub tile_id: Attribute<'a>,
    pub lhs_predicate_ty: Type<'a>,
    pub rhs_predicate_ty: Type<'a>,
    pub lhs_vector_ty: Type<'a>,
    pub rhs_vector_ty: Type<'a>,
}
