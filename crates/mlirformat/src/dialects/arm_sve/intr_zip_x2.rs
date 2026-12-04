#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op("arm_sve.intr.zip.x2", results(res), kinds(operands = [K::Vector, K::Vector]))]
pub struct ZipX2IntrOp<'a> {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v2_ty)]
    pub v2: ValueId,
    pub v1_ty: Type<'a>,
    pub v2_ty: Type<'a>,
    pub res: Type<'a>,
}
