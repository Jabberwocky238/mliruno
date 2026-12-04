#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sme.intr.cntsd", results(res))]
pub struct aarch64_sme_cntsd<'a> {
    pub res: Type<'a>,
}
