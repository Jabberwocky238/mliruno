#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.str", effects(write(operand = 1)), kinds(operands = [K::Integer, K::Any, K::Integer]))]
pub struct aarch64_sme_str<'a> {
    #[slot(index_ty)]
    pub index: ValueId,
    #[slot(store_address_ty)]
    pub store_address: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    pub store_address_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
}
