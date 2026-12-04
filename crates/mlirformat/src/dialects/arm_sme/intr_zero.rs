#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.zero", ods("tile_mask" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct aarch64_sme_zero<'a> {
    #[attr(int = "i32")]
    pub tile_mask: Attribute<'a>,
}
